use crate::error::BindingConfigError;
use crate::model::{EgressBindingsConfig, EgressKind};
use std::collections::HashSet;
use url::Url;

pub fn validate_config(cfg: &EgressBindingsConfig) -> Result<(), BindingConfigError> {
    let mut seen = HashSet::new();
    for b in &cfg.bindings {
        if b.id.trim().is_empty() {
            return Err(invalid("bindings[].id", "must not be empty"));
        }
        if !seen.insert(b.id.clone()) {
            return Err(BindingConfigError::DuplicateId { id: b.id.clone() });
        }
        validate_endpoint(&b.kind, &b.endpoint)?;
    }
    Ok(())
}

fn validate_endpoint(kind: &EgressKind, raw: &str) -> Result<(), BindingConfigError> {
    if raw.trim().is_empty() {
        return Err(invalid("bindings[].endpoint", "must not be empty"));
    }
    match kind {
        EgressKind::HttpProxy => validate_http_proxy_endpoint(raw),
    }
}

fn validate_http_proxy_endpoint(raw: &str) -> Result<(), BindingConfigError> {
    let url = Url::parse(raw)
        .map_err(|e| invalid("bindings[].endpoint", &format!("invalid URL: {e}")))?;
    if url.scheme() != "http" {
        return Err(invalid("bindings[].endpoint", "scheme must be http"));
    }
    if url.host_str().is_none() {
        return Err(invalid("bindings[].endpoint", "host is required"));
    }
    if url.port().is_none() {
        return Err(invalid("bindings[].endpoint", "explicit port is required"));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(invalid(
            "bindings[].endpoint",
            "must not contain embedded credentials",
        ));
    }
    Ok(())
}

fn invalid(field: &str, reason: &str) -> BindingConfigError {
    BindingConfigError::InvalidField {
        field: field.to_string(),
        reason: reason.to_string(),
    }
}
