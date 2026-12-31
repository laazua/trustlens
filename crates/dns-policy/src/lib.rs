pub mod config;
pub mod decision;
pub mod model;

pub use config::{DnsPolicyConfig, DnsPolicyError};
pub use decision::{decide, evaluate_access};
pub use model::{
    DnsPolicyAction, DnsPolicyDecision, DnsPolicyRule, DomainAccessAction, DomainAccessDecision,
    DomainAccessPolicy, DomainAccessRule,
};
