pub mod model;
pub mod policy;

pub use model::{AnonymizationPolicy, AnonymizedLogRecord, LogField};
pub use policy::{AnonymizationError, anonymize};
