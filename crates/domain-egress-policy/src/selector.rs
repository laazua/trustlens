use crate::error::DomainResolutionError;
use crate::model::{DomainEgressPolicy, SelectionRequest, SelectionResult};
use crate::resolver::DomainPolicyResolver;

pub trait EgressSelector {
    fn select(&self, req: &SelectionRequest) -> Result<SelectionResult, DomainResolutionError>;
}

impl EgressSelector for DomainEgressPolicy {
    fn select(&self, req: &SelectionRequest) -> Result<SelectionResult, DomainResolutionError> {
        let resolved = self.resolve(&req.domain)?;
        if resolved.egress_binding_id.is_empty() {
            return Err(DomainResolutionError::InvalidPolicy {
                source: crate::error::DomainPolicyConfigError::InvalidField {
                    field: "egress_binding_id".to_string(),
                    reason: "selected candidate is empty".to_string(),
                },
            });
        }
        Ok(SelectionResult {
            candidates: vec![resolved.egress_binding_id],
            matched_rule_id: resolved.matched_rule_id,
            match_kind: resolved.match_kind,
        })
    }
}
