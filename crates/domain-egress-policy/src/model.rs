use crate::error::DomainPolicyConfigError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainEgressRule {
    pub id: String,
    pub pattern: String,
    pub egress_binding_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainEgressPolicy {
    pub rules: Vec<DomainEgressRule>,
    pub default_egress_binding_id: Option<String>,
}

impl DomainEgressPolicy {
    pub fn validate(&self) -> Result<(), DomainPolicyConfigError> {
        crate::validate::validate_policy(self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EgressResolution {
    pub egress_binding_id: String,
    pub matched_rule_id: Option<String>,
    pub match_kind: MatchKind,
    pub matched_pattern: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatchKind {
    Exact,
    SuffixWildcard,
    Default,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectionRequest {
    pub domain: String,
}

impl SelectionRequest {
    pub fn new(domain: impl Into<String>) -> Self {
        Self {
            domain: domain.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectionResult {
    pub candidates: Vec<String>,
    pub matched_rule_id: Option<String>,
    pub match_kind: MatchKind,
}
