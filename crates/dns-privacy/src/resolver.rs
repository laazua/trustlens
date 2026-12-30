use crate::model::DnsQuery;
use std::net::IpAddr;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DnsResolveError {
    #[error("resolve failed")]
    Failed,
}

pub trait EgressDnsResolver: Send + Sync {
    fn resolve(&self, egress_id: &str, query: &DnsQuery) -> Result<Vec<IpAddr>, DnsResolveError>;
}
