use crate::audit::{AuditSink, NoopAuditSink};
use crate::egress::EgressConnector;
use crate::model::{EntryError, EntryState, GatewayEntryStatus, RoutedGatewayEntryConfig};
use crate::validate::{validate_connector_coverage, validate_routed_config};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::{Semaphore, oneshot};

pub struct GatewayEntry<C: EgressConnector + 'static> {
    config: RoutedGatewayEntryConfig,
    connectors: Arc<HashMap<String, Arc<C>>>,
    status: Arc<Mutex<GatewayEntryStatus>>,
    shutdown_tx: Option<oneshot::Sender<()>>,
    join: Option<tokio::task::JoinHandle<()>>,
    health_shutdown_tx: Option<oneshot::Sender<()>>,
    health_join: Option<tokio::task::JoinHandle<()>>,
    dns_shutdown_tx: Option<oneshot::Sender<()>>,
    dns_join: Option<tokio::task::JoinHandle<()>>,
    audit: Arc<dyn AuditSink>,
}

impl<C: EgressConnector + 'static> GatewayEntry<C> {
    pub fn new(
        config: RoutedGatewayEntryConfig,
        connectors: HashMap<String, C>,
    ) -> Result<Self, EntryError> {
        Self::with_audit_sink(config, connectors, Arc::new(NoopAuditSink))
    }

    pub fn with_audit_sink(
        config: RoutedGatewayEntryConfig,
        connectors: HashMap<String, C>,
        audit: Arc<dyn AuditSink>,
    ) -> Result<Self, EntryError> {
        validate_routed_config(&config)?;
        validate_connector_coverage(&config, &connectors)?;
        let egress_id = config
            .egresses
            .first()
            .map(|e| e.id.clone())
            .unwrap_or_else(|| "routed".to_string());
        let status = GatewayEntryStatus {
            state: EntryState::Stopped,
            listen_addr: config.listen_addr.clone(),
            egress_id,
            last_error: None,
        };
        let connectors = connectors
            .into_iter()
            .map(|(k, v)| (k, Arc::new(v)))
            .collect();
        Ok(Self {
            config,
            connectors: Arc::new(connectors),
            status: Arc::new(Mutex::new(status)),
            shutdown_tx: None,
            join: None,
            health_shutdown_tx: None,
            health_join: None,
            dns_shutdown_tx: None,
            dns_join: None,
            audit,
        })
    }

    pub async fn start(&mut self) -> Result<(), EntryError> {
        if matches!(
            self.status().state,
            EntryState::Running | EntryState::Starting
        ) {
            return Err(EntryError::StartFailed {
                reason: "already running".to_string(),
            });
        }
        validate_routed_config(&self.config)?;
        // connector 覆盖性在 new() 已校验；此处防御性检查
        for e in &self.config.egresses {
            if !self.connectors.contains_key(&e.id) {
                self.set_state(EntryState::Failed, Some("missing connector".to_string()));
                return Err(EntryError::StartFailed {
                    reason: format!("missing connector for egress id `{}`", e.id),
                });
            }
        }
        self.set_state(EntryState::Starting, None);

        let listener = tokio::net::TcpListener::bind(&self.config.listen_addr)
            .await
            .map_err(|e| {
                let reason = format!("bind failed: {e}");
                self.set_state(EntryState::Failed, Some(reason.clone()));
                EntryError::StartFailed { reason }
            })?;

        let local = listener.local_addr().map_err(|e| {
            let reason = format!("local addr failed: {e}");
            self.set_state(EntryState::Failed, Some(reason.clone()));
            EntryError::StartFailed { reason }
        })?;
        {
            let mut st = self.status.lock().unwrap();
            st.listen_addr = local.to_string();
            st.state = EntryState::Running;
            st.last_error = None;
        }

        if let (Some(refresher), Some(schedule)) = (
            self.config.health_refresher.clone(),
            self.config.health_schedule.clone(),
        ) {
            refresher.refresh(&schedule.egress_ids).await;
            let (health_tx, mut health_rx) = oneshot::channel::<()>();
            self.health_shutdown_tx = Some(health_tx);
            let health_join = tokio::spawn(async move {
                let mut ticker = tokio::time::interval(schedule.interval);
                ticker.tick().await;
                loop {
                    tokio::select! {
                        _ = &mut health_rx => break,
                        _ = ticker.tick() => {
                            refresher.refresh(&schedule.egress_ids).await;
                        }
                    }
                }
            });
            self.health_join = Some(health_join);
        }

        // DNS runtime
        if let Some(dns_settings) = self.config.dns_runtime.clone() {
            let socket = match tokio::net::UdpSocket::bind(&dns_settings.listen_addr).await {
                Ok(s) => s,
                Err(e) => {
                    let reason = format!("dns bind failed: {e}");
                    self.rollback_started().await;
                    self.set_state(EntryState::Failed, Some(reason.clone()));
                    return Err(EntryError::StartFailed { reason });
                }
            };
            if let Err(e) = socket.local_addr() {
                let reason = format!("dns local addr failed: {e}");
                self.rollback_started().await;
                self.set_state(EntryState::Failed, Some(reason.clone()));
                return Err(EntryError::StartFailed { reason });
            }
            let (dns_tx, dns_rx) = oneshot::channel::<()>();
            self.dns_shutdown_tx = Some(dns_tx);
            let handler = dns_settings.handler.clone();
            self.dns_join = Some(tokio::spawn(async move {
                crate::dns::serve_udp_bound(socket, handler, dns_rx).await;
            }));
        }

        let (tx, mut rx) = oneshot::channel::<()>();
        self.shutdown_tx = Some(tx);
        let connectors = self.connectors.clone();
        let policy = self.config.policy.clone();
        let allowlist = self.config.allowlist.clone();
        let failover = self.config.failover.clone();
        let health_view = self.config.health_view.clone();
        let candidate_selector = self.config.candidate_selector.clone();
        let geo_filter = self.config.geo_filter.clone();
        let audit = self.audit.clone();
        let status = self.status.clone();
        let limit = Arc::new(Semaphore::new(self.config.max_connections));

        let join = tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = &mut rx => {
                        break;
                    }
                    accepted = listener.accept() => {
                        match accepted {
                            Ok((stream, _peer)) => {
                                let permit = match limit.clone().try_acquire_owned() {
                                    Ok(p) => p,
                                    Err(_) => {
                                        tokio::spawn(async move {
                                            use tokio::io::AsyncWriteExt;
                                            let mut s = stream;
                                            let _ = s.write_all(b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await;
                                        });
                                        continue;
                                    }
                                };
                                let connectors = connectors.clone();
                                let policy = policy.clone();
                                let allowlist = allowlist.clone();
                                let failover = failover.clone();
                                let health_view = health_view.clone();
                                let candidate_selector = candidate_selector.clone();
                                let geo_filter = geo_filter.clone();
                                let audit = audit.clone();
                                tokio::spawn(async move {
                                    let _permit = permit;
                                    let _ = crate::proxy::handle_connection(stream, connectors, policy, allowlist, failover, health_view, candidate_selector, geo_filter, audit).await;
                                });
                            }
                            Err(_) => {
                                let mut st = status.lock().unwrap();
                                if st.state == EntryState::Running {
                                    st.state = EntryState::Failed;
                                    st.last_error = Some("accept failed".to_string());
                                }
                                break;
                            }
                        }
                    }
                }
            }
        });
        self.join = Some(join);
        Ok(())
    }

    pub fn status(&self) -> GatewayEntryStatus {
        self.status.lock().unwrap().clone()
    }

    pub async fn stop(&mut self) -> Result<(), EntryError> {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        if let Some(join) = self.join.take() {
            join.await.map_err(|e| EntryError::StopFailed {
                reason: format!("join failed: {e}"),
            })?;
        }
        if let Some(tx) = self.health_shutdown_tx.take() {
            let _ = tx.send(());
        }
        if let Some(join) = self.health_join.take() {
            join.await.map_err(|e| EntryError::StopFailed {
                reason: format!("health join failed: {e}"),
            })?;
        }
        if let Some(tx) = self.dns_shutdown_tx.take() {
            let _ = tx.send(());
        }
        if let Some(join) = self.dns_join.take() {
            join.await.map_err(|e| EntryError::StopFailed {
                reason: format!("dns join failed: {e}"),
            })?;
        }
        let mut st = self.status.lock().unwrap();
        st.state = EntryState::Stopped;
        Ok(())
    }

    async fn rollback_started(&mut self) {
        if let Some(tx) = self.health_shutdown_tx.take() {
            let _ = tx.send(());
        }
        if let Some(join) = self.health_join.take() {
            let _ = join.await;
        }
    }

    fn set_state(&self, state: EntryState, err: Option<String>) {
        let mut st = self.status.lock().unwrap();
        st.state = state;
        st.last_error = err;
    }
}
