pub mod detector;
pub mod model;

pub use detector::detect;
pub use model::{DnsPollutionCheck, DnsPollutionEvidence, DnsPollutionReport, DnsPollutionStatus};
