use crate::config::EncryptedDnsUpstreamConfig;
use crate::error::TransportError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsExchangeRequest {
    pub upstream: EncryptedDnsUpstreamConfig,
    pub dns_message: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsExchangeResponse {
    pub dns_message: Vec<u8>,
}

pub trait EncryptedDnsTransport: Send + Sync {
    fn exchange(&self, req: &DnsExchangeRequest) -> Result<DnsExchangeResponse, TransportError>;
}

pub fn encode_dot_frame(dns_message: &[u8]) -> Result<Vec<u8>, TransportError> {
    if dns_message.len() > u16::MAX as usize {
        return Err(TransportError::InvalidResponse);
    }
    let mut out = Vec::with_capacity(2 + dns_message.len());
    out.extend_from_slice(&(dns_message.len() as u16).to_be_bytes());
    out.extend_from_slice(dns_message);
    Ok(out)
}

#[derive(Debug, Default, Clone)]
pub struct FailClosedTransport;

impl EncryptedDnsTransport for FailClosedTransport {
    fn exchange(&self, _req: &DnsExchangeRequest) -> Result<DnsExchangeResponse, TransportError> {
        Err(TransportError::TransportFailure)
    }
}
