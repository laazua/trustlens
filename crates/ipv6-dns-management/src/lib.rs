pub mod model;
pub mod policy;

pub use model::{DnsRecordType, Ipv6DnsDecision, Ipv6DnsMode, Ipv6DnsPolicy};
pub use policy::{Ipv6DnsPolicyError, evaluate};
