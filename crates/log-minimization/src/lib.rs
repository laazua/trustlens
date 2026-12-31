pub mod model;
pub mod policy;

pub use model::{LogMinimizationPolicy, MetadataField, MinimizedLogRecord};
pub use policy::{LogMinimizationError, minimize};
