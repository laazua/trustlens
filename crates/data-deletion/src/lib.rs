pub mod model;
pub mod store;

pub use model::{DataRecord, DeletionReport, DeletionRequest};
pub use store::{DataStore, DeletionError};
