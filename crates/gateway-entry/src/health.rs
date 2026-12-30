use crate::model::{EgressHealthState, HealthRefresher, HealthView};
use egress_health::probe::ProbeFuture;
use egress_health::{EgressHealthProbe, EgressHealthStatus, HealthChecker};
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

pub struct EndpointHealthProbe {
    endpoints: HashMap<String, String>,
    timeout: Duration,
}

impl EndpointHealthProbe {
    pub fn new(endpoints: HashMap<String, String>, timeout: Duration) -> Self {
        Self { endpoints, timeout }
    }
}

impl EgressHealthProbe for EndpointHealthProbe {
    fn probe(&self, egress_id: &str) -> ProbeFuture<'_> {
        let endpoint = self.endpoints.get(egress_id).cloned();
        let timeout = self.timeout;
        Box::pin(async move {
            let Some(endpoint) = endpoint else {
                return Err("unknown egress".to_string());
            };
            let url = url::Url::parse(&endpoint).map_err(|_| "invalid endpoint".to_string())?;
            let host = url
                .host_str()
                .ok_or_else(|| "invalid endpoint".to_string())?;
            let port = url.port().ok_or_else(|| "invalid endpoint".to_string())?;
            let addr = format!("{host}:{port}");
            match tokio::time::timeout(timeout, tokio::net::TcpStream::connect(addr)).await {
                Ok(Ok(_)) => Ok(()),
                Ok(Err(_)) => Err("connect failed".to_string()),
                Err(_) => Err("timeout".to_string()),
            }
        })
    }
}

pub struct HealthCheckerView {
    checker: Arc<HealthChecker<EndpointHealthProbe>>,
}

impl HealthCheckerView {
    pub fn new(checker: Arc<HealthChecker<EndpointHealthProbe>>) -> Self {
        Self { checker }
    }
}

impl HealthView for HealthCheckerView {
    fn health_status(&self, egress_id: &str) -> EgressHealthState {
        match self.checker.last_result(egress_id).status {
            EgressHealthStatus::Healthy => EgressHealthState::Healthy,
            EgressHealthStatus::Unhealthy => EgressHealthState::Unhealthy,
            EgressHealthStatus::Unknown => EgressHealthState::Unknown,
        }
    }
}

impl HealthRefresher for HealthCheckerView {
    fn refresh<'a>(
        &'a self,
        egress_ids: &'a [String],
    ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {
            let mut set = tokio::task::JoinSet::new();
            for id in egress_ids {
                let checker = self.checker.clone();
                let id = id.clone();
                set.spawn(async move {
                    let _ = checker.check(&id).await;
                });
            }
            while set.join_next().await.is_some() {}
        })
    }
}
