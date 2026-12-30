use std::net::IpAddr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsQuery {
    pub domain: String,
    pub record_type: DnsRecordType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DnsRecordType {
    A,
    AAAA,
    Other(u16),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsResolutionResult {
    pub egress_binding_id: String,
    pub addresses: Vec<IpAddr>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DnsOutcome {
    Intercepted(DnsResolutionResult),
    NotIntercepted,
}
