use crate::error::ChannelConfigError;
use crate::model::AppIsolationConfig;
use std::collections::HashSet;

pub fn validate_config(cfg: &AppIsolationConfig) -> Result<(), ChannelConfigError> {
    if cfg.channels.is_empty() {
        return Err(ChannelConfigError::InvalidField {
            field: "channels".to_string(),
            reason: "at least one channel is required".to_string(),
        });
    }

    let mut seen_ids = HashSet::new();
    let mut seen_addrs = HashSet::new();
    for (idx, ch) in cfg.channels.iter().enumerate() {
        let id = ch.channel_id.trim();
        if id.is_empty() {
            return Err(ChannelConfigError::InvalidField {
                field: format!("channels[{idx}].channel_id"),
                reason: "channel_id must not be empty".to_string(),
            });
        }
        if !seen_ids.insert(id.to_string()) {
            return Err(ChannelConfigError::DuplicateChannelId {
                channel_id: id.to_string(),
            });
        }

        let addr = ch.listen_addr.trim();
        if addr.is_empty() {
            return Err(ChannelConfigError::InvalidField {
                field: format!("channels[{idx}].listen_addr"),
                reason: "listen_addr must not be empty".to_string(),
            });
        }
        let is_ephemeral = addr.ends_with(":0");
        if !is_ephemeral && !seen_addrs.insert(addr.to_string()) {
            return Err(ChannelConfigError::DuplicateListenAddr {
                listen_addr: addr.to_string(),
            });
        }
        if ch.max_connections == 0 {
            return Err(ChannelConfigError::InvalidField {
                field: format!("channels[{idx}].max_connections"),
                reason: "max_connections must be greater than 0".to_string(),
            });
        }
        if ch.egresses.is_empty() {
            return Err(ChannelConfigError::InvalidField {
                field: format!("channels[{idx}].egresses"),
                reason: "at least one egress binding is required".to_string(),
            });
        }

        // Delegate to gateway-entry routed config validation for policy/egress coherence.
        let routed = gateway_entry::RoutedGatewayEntryConfig {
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
        };
        gateway_entry::validate::validate_routed_config(&routed).map_err(|e| match e {
            gateway_entry::EntryError::InvalidConfig { field, reason } => {
                ChannelConfigError::InvalidField {
                    field: format!("channels[{idx}].{field}"),
                    reason,
                }
            }
            other => ChannelConfigError::InvalidField {
                field: format!("channels[{idx}]"),
                reason: other.to_string(),
            },
        })?;
    }
    Ok(())
}
