use crate::error::{ChannelConfigError, ChannelRuntimeError};
use crate::model::{
    AppIsolationConfig, ApplicationIsolationChannelConfig, ChannelRuntimeState, ChannelState,
};
use crate::validate::validate_config;
use gateway_entry::{EgressConnector, GatewayEntry, RoutedGatewayEntryConfig};
use std::collections::HashMap;

struct ChannelHandle<C: EgressConnector + 'static> {
    channel_id: String,
    entry: GatewayEntry<C>,
}

pub struct AppIsolationManager<C: EgressConnector + 'static> {
    channels: Vec<ChannelHandle<C>>,
}

impl<C: EgressConnector + 'static> AppIsolationManager<C> {
    pub async fn start(
        config: AppIsolationConfig,
        mut connectors: HashMap<String, HashMap<String, C>>,
    ) -> Result<Self, ChannelRuntimeError> {
        validate_config(&config).map_err(|e| ChannelRuntimeError::StartFailed {
            channel_id: "<config>".to_string(),
            reason: e.to_string(),
        })?;

        let mut channels: Vec<ChannelHandle<C>> = Vec::new();
        for ch in config.channels {
            let channel_id = ch.channel_id.clone();
            if let Err(reason) = Self::start_one(&mut channels, &mut connectors, ch).await {
                for started in &mut channels {
                    let _ = started.entry.stop().await;
                }
                return Err(ChannelRuntimeError::StartFailed { channel_id, reason });
            }
        }

        Ok(Self { channels })
    }

    async fn start_one(
        channels: &mut Vec<ChannelHandle<C>>,
        connectors: &mut HashMap<String, HashMap<String, C>>,
        ch: ApplicationIsolationChannelConfig,
    ) -> Result<(), String> {
        if !ch.enabled {
            return Err("channel is disabled".to_string());
        }
        let channel_id = ch.channel_id.clone();
        let routed = to_routed(&ch);
        let ch_connectors = connectors
            .remove(&channel_id)
            .ok_or_else(|| "missing connectors for channel".to_string())?;

        let mut entry = GatewayEntry::new(routed, ch_connectors).map_err(|e| e.to_string())?;
        entry.start().await.map_err(|e| e.to_string())?;
        channels.push(ChannelHandle { channel_id, entry });
        Ok(())
    }

    pub fn statuses(&self) -> Vec<ChannelRuntimeState> {
        self.channels
            .iter()
            .map(|ch| {
                let st = ch.entry.status();
                ChannelRuntimeState {
                    channel_id: ch.channel_id.clone(),
                    state: map_state(st.state),
                    listen_addr: st.listen_addr,
                    last_error: st.last_error,
                }
            })
            .collect()
    }

    pub fn listen_addr(&self, channel_id: &str) -> Option<String> {
        self.channels
            .iter()
            .find(|c| c.channel_id == channel_id)
            .map(|c| c.entry.status().listen_addr)
    }

    pub async fn stop(&mut self) -> Result<(), ChannelRuntimeError> {
        for ch in &mut self.channels {
            ch.entry
                .stop()
                .await
                .map_err(|e| ChannelRuntimeError::StopFailed {
                    channel_id: ch.channel_id.clone(),
                    reason: e.to_string(),
                })?;
        }
        Ok(())
    }
}

fn to_routed(ch: &ApplicationIsolationChannelConfig) -> RoutedGatewayEntryConfig {
    RoutedGatewayEntryConfig {
        listen_addr: ch.listen_addr.clone(),
        policy: ch.policy.clone(),
        egresses: ch.egresses.clone(),
        max_connections: ch.max_connections,
        allowlist: None,
        failover: None,
        health_view: None,
        health_schedule: None,
        health_refresher: None,
        candidate_selector: None,
        geo_filter: None,
        dns_runtime: None,
    }
}

fn map_state(state: gateway_entry::EntryState) -> ChannelState {
    match state {
        gateway_entry::EntryState::Starting => ChannelState::Starting,
        gateway_entry::EntryState::Running => ChannelState::Running,
        gateway_entry::EntryState::Stopped => ChannelState::Stopped,
        gateway_entry::EntryState::Failed => ChannelState::Failed,
    }
}

#[allow(dead_code)]
fn _config_err(e: ChannelConfigError) -> ChannelRuntimeError {
    ChannelRuntimeError::StartFailed {
        channel_id: "<config>".to_string(),
        reason: e.to_string(),
    }
}
