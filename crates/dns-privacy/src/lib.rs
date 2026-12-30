pub mod cache;
pub mod config;
pub mod error;
pub mod model;
pub mod resolver;
pub mod service;

pub use cache::{DnsCache, DnsCacheKey, InMemoryDnsCache};
pub use config::{DnsPrivacyConfig, ProtectedDomainMatcher};
pub use error::DnsPrivacyError;
pub use model::{DnsOutcome, DnsQuery, DnsRecordType, DnsResolutionResult};
pub use resolver::{DnsResolveError, EgressDnsResolver};
pub use service::DnsPrivacyService;
