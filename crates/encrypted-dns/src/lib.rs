pub mod config;
pub mod error;
pub mod message;
pub mod resolver;
pub mod transport;

pub use config::{DnsUpstreamKind, EncryptedDnsUpstreamConfig};
pub use error::{EncryptedDnsError, TransportError};
pub use message::{build_query, parse_addresses};
pub use resolver::EncryptedDnsResolver;
pub use transport::{
    DnsExchangeRequest, DnsExchangeResponse, EncryptedDnsTransport, FailClosedTransport,
    RealEncryptedDnsTransport, encode_dot_frame,
};
