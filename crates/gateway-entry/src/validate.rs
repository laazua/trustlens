use crate::model::{
    EgressKind, EntryError, GatewayEntryConfig, RoutedGatewayEntryConfig, map_binding_config_error,
};
use std::collections::HashSet;

pub fn validate_config(cfg: &GatewayEntryConfig) -> Result<(), EntryError> {
    validate_listen_addr(&cfg.listen_addr)?;
    validate_egress(&cfg.egress)?;
    if cfg.max_connections == 0 {
        return Err(invalid("max_connections", "must be greater than 0"));
    }
    Ok(())
}

pub fn validate_routed_config(cfg: &RoutedGatewayEntryConfig) -> Result<(), EntryError> {
    validate_listen_addr(&cfg.listen_addr)?;
    if cfg.max_connections == 0 {
        return Err(invalid("max_connections", "must be greater than 0"));
    }
    if cfg.egresses.is_empty() {
        return Err(invalid("egresses", "must not be empty"));
    }

    let mut seen = HashSet::new();
    for e in &cfg.egresses {
        validate_egress(e)?;
        if !seen.insert(e.id.clone()) {
            return Err(invalid(
                "egress.id",
                &format!("duplicate egress id `{}`", e.id),
            ));
        }
    }

    cfg.policy.validate().map_err(map_policy_config_error)?;
    if let Some(allowlist) = &cfg.allowlist {
        allowlist.validate().map_err(map_policy_config_error)?;
    }

    // 策略引用的出口 id 必须存在
    let ids: HashSet<&str> = cfg.egresses.iter().map(|e| e.id.as_str()).collect();
    for rule in &cfg.policy.rules {
        if !ids.contains(rule.egress_binding_id.as_str()) {
            return Err(invalid(
                "policy.rules[].egress_binding_id",
                &format!(
                    "referenced egress id `{}` not found",
                    rule.egress_binding_id
                ),
            ));
        }
    }
    if let Some(default_id) = &cfg.policy.default_egress_binding_id {
        if !ids.contains(default_id.as_str()) {
            return Err(invalid(
                "policy.default_egress_binding_id",
                &format!("referenced egress id `{}` not found", default_id),
            ));
        }
    }
    Ok(())
}

pub fn validate_connector_coverage<C>(
    cfg: &RoutedGatewayEntryConfig,
    connectors: &std::collections::HashMap<String, C>,
) -> Result<(), EntryError> {
    for e in &cfg.egresses {
        if !connectors.contains_key(&e.id) {
            return Err(invalid(
                "egresses",
                &format!("missing connector for egress id `{}`", e.id),
            ));
        }
    }
    Ok(())
}

fn validate_listen_addr(addr: &str) -> Result<(), EntryError> {
    if addr.trim().is_empty() {
        return Err(invalid("listen_addr", "must not be empty"));
    }
    addr.parse::<std::net::SocketAddr>()
        .map_err(|e| invalid("listen_addr", &format!("invalid socket address: {e}")))?;
    Ok(())
}

fn validate_egress(egress: &crate::model::EgressBinding) -> Result<(), EntryError> {
    let eb = egress_binding::EgressBinding {
        id: egress.id.clone(),
        kind: match egress.kind {
            EgressKind::HttpProxy => egress_binding::EgressKind::HttpProxy,
        },
        endpoint: egress.endpoint.clone(),
        enabled: egress.enabled,
    };
    egress_binding::EgressBindingsConfig {
        bindings: vec![eb.clone()],
    }
    .validate()
    .map_err(map_binding_config_error)?;
    if !eb.enabled {
        return Err(invalid("egress.enabled", "binding is disabled"));
    }
    Ok(())
}

fn map_policy_config_error(err: domain_egress_policy::DomainPolicyConfigError) -> EntryError {
    match err {
        domain_egress_policy::DomainPolicyConfigError::InvalidField { field, reason } => {
            invalid(&format!("policy.{field}"), &reason)
        }
        domain_egress_policy::DomainPolicyConfigError::DuplicatePattern { pattern } => invalid(
            "policy.rules[].pattern",
            &format!("duplicate pattern `{pattern}`"),
        ),
    }
}

fn invalid(field: &str, reason: &str) -> EntryError {
    EntryError::InvalidConfig {
        field: field.to_string(),
        reason: reason.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{EgressBinding, GatewayEntryConfig};

    fn valid_cfg() -> GatewayEntryConfig {
        GatewayEntryConfig::new(
            "127.0.0.1:8080",
            EgressBinding::http_proxy("egress-1", "http://127.0.0.1:8081"),
        )
    }

    #[test]
    fn accepts_valid_config() {
        assert!(validate_config(&valid_cfg()).is_ok());
    }

    #[test]
    fn rejects_empty_listen_addr() {
        let mut cfg = valid_cfg();
        cfg.listen_addr = "".into();
        let err = validate_config(&cfg).unwrap_err();
        assert!(matches!(err, EntryError::InvalidConfig { field, .. } if field == "listen_addr"));
    }

    #[test]
    fn rejects_bad_listen_addr() {
        let mut cfg = valid_cfg();
        cfg.listen_addr = "not-an-addr".into();
        let err = validate_config(&cfg).unwrap_err();
        assert!(matches!(err, EntryError::InvalidConfig { field, .. } if field == "listen_addr"));
    }

    #[test]
    fn rejects_empty_egress_id() {
        let mut cfg = valid_cfg();
        cfg.egress.id = "".into();
        let err = validate_config(&cfg).unwrap_err();
        assert!(matches!(err, EntryError::InvalidConfig { field, .. } if field == "egress.id"));
    }

    #[test]
    fn rejects_non_http_egress() {
        let mut cfg = valid_cfg();
        cfg.egress.endpoint = "socks5://127.0.0.1:1080".into();
        let err = validate_config(&cfg).unwrap_err();
        assert!(
            matches!(err, EntryError::InvalidConfig { field, .. } if field == "egress.endpoint")
        );
    }

    #[test]
    fn rejects_egress_without_port() {
        let mut cfg = valid_cfg();
        cfg.egress.endpoint = "http://127.0.0.1".into();
        let err = validate_config(&cfg).unwrap_err();
        assert!(
            matches!(err, EntryError::InvalidConfig { field, .. } if field == "egress.endpoint")
        );
    }

    #[test]
    fn rejects_egress_credentials() {
        let mut cfg = valid_cfg();
        cfg.egress.endpoint = "http://u:p@127.0.0.1:8081".into();
        let err = validate_config(&cfg).unwrap_err();
        assert!(
            matches!(err, EntryError::InvalidConfig { field, .. } if field == "egress.endpoint")
        );
    }

    #[test]
    fn rejects_zero_max_connections() {
        let mut cfg = valid_cfg();
        cfg.max_connections = 0;
        let err = validate_config(&cfg).unwrap_err();
        assert!(
            matches!(err, EntryError::InvalidConfig { field, .. } if field == "max_connections")
        );
    }
}
