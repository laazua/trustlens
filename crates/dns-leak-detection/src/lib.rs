pub mod detector;
pub mod model;

pub use detector::detect;
pub use model::{DnsLeakCheck, DnsLeakEvidence, DnsLeakReport, DnsLeakStatus};
