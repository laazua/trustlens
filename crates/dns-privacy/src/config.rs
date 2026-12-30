use crate::error::DnsPrivacyError;
use domain_egress_policy::validate::{
    NormalizedPattern, normalize_domain, normalize_pattern, pattern_key,
};
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DnsPrivacyConfig {
    pub protected_domains: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtectedDomainMatcher {
    exact: HashSet<String>,
    suffix: Vec<String>,
}

impl DnsPrivacyConfig {
    pub fn validate(&self) -> Result<(), DnsPrivacyError> {
        ProtectedDomainMatcher::new(self).map(|_| ())
    }
}

impl ProtectedDomainMatcher {
    pub fn new(config: &DnsPrivacyConfig) -> Result<Self, DnsPrivacyError> {
        if config.protected_domains.is_empty() {
            return Err(DnsPrivacyError::InvalidConfig {
                field: "protected_domains".to_string(),
                reason: "must not be empty".to_string(),
            });
        }
        let mut seen = HashSet::new();
        let mut exact = HashSet::new();
        let mut suffix = Vec::new();
        for (idx, p) in config.protected_domains.iter().enumerate() {
            let normalized =
                normalize_pattern(p).map_err(|reason| DnsPrivacyError::InvalidConfig {
                    field: format!("protected_domains[{idx}]"),
                    reason,
                })?;
            let key = pattern_key(&normalized);
            if !seen.insert(key.clone()) {
                return Err(DnsPrivacyError::InvalidConfig {
                    field: "protected_domains".to_string(),
                    reason: format!("duplicate pattern `{key}`"),
                });
            }
            match normalized {
                NormalizedPattern::Exact(d) => {
                    exact.insert(d);
                }
                NormalizedPattern::SuffixWildcard { suffix: s, .. } => {
                    suffix.push(s);
                }
            }
        }
        Ok(Self { exact, suffix })
    }

    pub fn is_protected(&self, domain: &str) -> Result<bool, DnsPrivacyError> {
        let d = normalize_domain(domain).map_err(|_| DnsPrivacyError::InvalidQuery)?;
        if self.exact.contains(&d) {
            return Ok(true);
        }
        for s in &self.suffix {
            if d == *s || d.ends_with(&format!(".{s}")) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
