use crate::error::EncryptedDnsError;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DnsUpstreamKind {
    Doh,
    Dot,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct EncryptedDnsUpstreamConfig {
    pub kind: DnsUpstreamKind,
    pub endpoint: String,
    pub server_name: String,
    pub timeout_ms: u64,
}

impl EncryptedDnsUpstreamConfig {
    pub fn validate(&self) -> Result<(), EncryptedDnsError> {
        if self.server_name.trim().is_empty() {
            return Err(EncryptedDnsError::InvalidConfig {
                field: "server_name".to_string(),
                reason: "must not be empty".to_string(),
            });
        }
        if self.timeout_ms == 0 {
            return Err(EncryptedDnsError::InvalidConfig {
                field: "timeout_ms".to_string(),
                reason: "must be > 0".to_string(),
            });
        }
        let endpoint = self.endpoint.trim();
        if endpoint.is_empty() {
            return Err(EncryptedDnsError::InvalidConfig {
                field: "endpoint".to_string(),
                reason: "must not be empty".to_string(),
            });
        }
        if endpoint.chars().any(|c| c.is_whitespace()) {
            return Err(EncryptedDnsError::InvalidConfig {
                field: "endpoint".to_string(),
                reason: "must not contain whitespace".to_string(),
            });
        }
        match self.kind {
            DnsUpstreamKind::Doh => {
                let lower = endpoint.to_ascii_lowercase();
                if !(lower.starts_with("https://") && endpoint.len() > "https://".len()) {
                    return Err(EncryptedDnsError::InvalidConfig {
                        field: "endpoint".to_string(),
                        reason: "doh endpoint must use https://".to_string(),
                    });
                }
            }
            DnsUpstreamKind::Dot => {
                let lower = endpoint.to_ascii_lowercase();
                if lower.starts_with("http://")
                    || lower.starts_with("https://")
                    || lower.starts_with("udp://")
                {
                    return Err(EncryptedDnsError::InvalidConfig {
                        field: "endpoint".to_string(),
                        reason: "dot endpoint must not use plaintext/non-tls scheme".to_string(),
                    });
                }
                let host_port = lower.strip_prefix("tls://").unwrap_or(endpoint);
                let Some((host, port)) = host_port.rsplit_once(':') else {
                    return Err(EncryptedDnsError::InvalidConfig {
                        field: "endpoint".to_string(),
                        reason: "dot endpoint must include explicit host:port".to_string(),
                    });
                };
                if host.trim().is_empty() || port.parse::<u16>().is_err() {
                    return Err(EncryptedDnsError::InvalidConfig {
                        field: "endpoint".to_string(),
                        reason: "dot endpoint must include valid host:port".to_string(),
                    });
                }
            }
        }
        Ok(())
    }

    pub fn normalized_endpoint(&self) -> String {
        let ep = self.endpoint.trim();
        match self.kind {
            DnsUpstreamKind::Dot => ep.strip_prefix("tls://").unwrap_or(ep).to_string(),
            DnsUpstreamKind::Doh => ep.to_string(),
        }
    }
}
