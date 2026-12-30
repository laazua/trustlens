use crate::config::EncryptedDnsUpstreamConfig;
use crate::message::{build_query, parse_addresses};
use crate::transport::{DnsExchangeRequest, EncryptedDnsTransport};
use dns_privacy::{DnsQuery, DnsResolveError, EgressDnsResolver};
use std::net::IpAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU16, Ordering};

pub struct EncryptedDnsResolver {
    upstream: EncryptedDnsUpstreamConfig,
    transport: Arc<dyn EncryptedDnsTransport>,
    next_id: AtomicU16,
}

impl EncryptedDnsResolver {
    pub fn new(
        upstream: EncryptedDnsUpstreamConfig,
        transport: Arc<dyn EncryptedDnsTransport>,
    ) -> Result<Self, crate::error::EncryptedDnsError> {
        upstream.validate()?;
        Ok(Self {
            upstream,
            transport,
            next_id: AtomicU16::new(1),
        })
    }

    fn next_id(&self) -> u16 {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        if id == 0 { 1 } else { id }
    }
}

impl EgressDnsResolver for EncryptedDnsResolver {
    fn resolve(&self, _egress_id: &str, query: &DnsQuery) -> Result<Vec<IpAddr>, DnsResolveError> {
        let id = self.next_id();
        let dns_message = build_query(id, query).map_err(|_| DnsResolveError::Failed)?;
        let resp = self
            .transport
            .exchange(&DnsExchangeRequest {
                upstream: self.upstream.clone(),
                dns_message,
            })
            .map_err(|_| DnsResolveError::Failed)?;
        parse_addresses(id, query, &resp.dns_message).map_err(|_| DnsResolveError::Failed)
    }
}
