use crate::model::{AccessError, AccessRequest};
use url::Url;

pub fn validate_request(request: &AccessRequest) -> Result<(), AccessError> {
    validate_proxy(&request.proxy.url)?;
    validate_target(&request.target.url)?;
    if request.timeout.is_zero() {
        return Err(AccessError::InvalidInput {
            field: "timeout".to_string(),
            reason: "must be greater than 0".to_string(),
        });
    }
    if request.max_response_bytes == 0 {
        return Err(AccessError::InvalidInput {
            field: "max_response_bytes".to_string(),
            reason: "must be greater than 0".to_string(),
        });
    }
    Ok(())
}

fn validate_proxy(raw: &str) -> Result<(), AccessError> {
    if raw.trim().is_empty() {
        return Err(invalid("proxy", "must not be empty"));
    }
    let url = Url::parse(raw).map_err(|e| invalid("proxy", &format!("invalid URL: {e}")))?;
    if url.scheme() != "http" {
        return Err(invalid("proxy", "scheme must be http"));
    }
    if url.host_str().is_none() {
        return Err(invalid("proxy", "host is required"));
    }
    if url.port().is_none() {
        return Err(invalid("proxy", "explicit port is required"));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(invalid("proxy", "embedded credentials are not allowed"));
    }
    Ok(())
}

fn validate_target(raw: &str) -> Result<(), AccessError> {
    if raw.trim().is_empty() {
        return Err(invalid("target", "must not be empty"));
    }
    let url = Url::parse(raw).map_err(|e| invalid("target", &format!("invalid URL: {e}")))?;
    if url.scheme() != "https" {
        return Err(invalid("target", "scheme must be https"));
    }
    if url.host_str().is_none() {
        return Err(invalid("target", "host is required"));
    }
    Ok(())
}

fn invalid(field: &str, reason: &str) -> AccessError {
    AccessError::InvalidInput {
        field: field.to_string(),
        reason: reason.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::AccessRequest;
    use std::time::Duration;

    #[test]
    fn accepts_valid_request() {
        let req = AccessRequest::new("http://127.0.0.1:8081", "https://example.com/a?q=1");
        assert!(validate_request(&req).is_ok());
    }

    #[test]
    fn rejects_missing_proxy() {
        let req = AccessRequest::new("", "https://example.com");
        let err = validate_request(&req).unwrap_err();
        assert!(matches!(err, AccessError::InvalidInput { field, .. } if field == "proxy"));
    }

    #[test]
    fn rejects_non_http_proxy() {
        let req = AccessRequest::new("socks5://127.0.0.1:1080", "https://example.com");
        let err = validate_request(&req).unwrap_err();
        assert!(matches!(err, AccessError::InvalidInput { field, .. } if field == "proxy"));
    }

    #[test]
    fn rejects_proxy_without_port() {
        let req = AccessRequest::new("http://127.0.0.1", "https://example.com");
        let err = validate_request(&req).unwrap_err();
        assert!(matches!(err, AccessError::InvalidInput { field, .. } if field == "proxy"));
    }

    #[test]
    fn rejects_proxy_credentials() {
        let req = AccessRequest::new("http://user:pass@127.0.0.1:8081", "https://example.com");
        let err = validate_request(&req).unwrap_err();
        assert!(matches!(err, AccessError::InvalidInput { field, .. } if field == "proxy"));
    }

    #[test]
    fn rejects_non_https_target() {
        let req = AccessRequest::new("http://127.0.0.1:8081", "http://example.com");
        let err = validate_request(&req).unwrap_err();
        assert!(matches!(err, AccessError::InvalidInput { field, .. } if field == "target"));
    }

    #[test]
    fn rejects_bad_target_url() {
        let req = AccessRequest::new("http://127.0.0.1:8081", "not a url");
        let err = validate_request(&req).unwrap_err();
        assert!(matches!(err, AccessError::InvalidInput { field, .. } if field == "target"));
    }

    #[test]
    fn rejects_zero_timeout() {
        let mut req = AccessRequest::new("http://127.0.0.1:8081", "https://example.com");
        req.timeout = Duration::from_secs(0);
        let err = validate_request(&req).unwrap_err();
        assert!(matches!(err, AccessError::InvalidInput { field, .. } if field == "timeout"));
    }

    #[test]
    fn rejects_zero_max_response_bytes() {
        let mut req = AccessRequest::new("http://127.0.0.1:8081", "https://example.com");
        req.max_response_bytes = 0;
        let err = validate_request(&req).unwrap_err();
        assert!(
            matches!(err, AccessError::InvalidInput { field, .. } if field == "max_response_bytes")
        );
    }
}
