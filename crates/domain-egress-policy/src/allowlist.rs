use crate::error::{DomainPolicyConfigError, DomainResolutionError};
use crate::validate::{NormalizedPattern, normalize_domain, normalize_pattern, pattern_key};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllowlistRule {
    pub pattern: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TargetAllowlist {
    pub rules: Vec<AllowlistRule>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllowlistDecision {
    pub allowed: bool,
    pub matched_pattern: Option<String>,
    pub reason: String,
}

impl TargetAllowlist {
    pub fn validate(&self) -> Result<(), DomainPolicyConfigError> {
        let mut seen = std::collections::HashSet::new();
        for rule in &self.rules {
            let normalized = normalize_pattern(&rule.pattern).map_err(|reason| {
                DomainPolicyConfigError::InvalidField {
                    field: "allowlist[].pattern".to_string(),
                    reason,
                }
            })?;
            let key = pattern_key(&normalized);
            if !seen.insert(key.clone()) {
                return Err(DomainPolicyConfigError::DuplicatePattern { pattern: key });
            }
        }
        Ok(())
    }

    pub fn check(&self, domain: &str) -> Result<AllowlistDecision, DomainResolutionError> {
        self.validate()
            .map_err(|source| DomainResolutionError::InvalidPolicy { source })?;
        let normalized_domain =
            normalize_domain(domain).map_err(|reason| DomainResolutionError::InvalidDomain {
                domain: domain.to_string(),
                reason,
            })?;

        // exact first
        for rule in &self.rules {
            let p = normalize_pattern(&rule.pattern).map_err(|reason| {
                DomainResolutionError::InvalidPolicy {
                    source: DomainPolicyConfigError::InvalidField {
                        field: "allowlist[].pattern".to_string(),
                        reason,
                    },
                }
            })?;
            if let NormalizedPattern::Exact(ref d) = p {
                if d == &normalized_domain {
                    return Ok(AllowlistDecision {
                        allowed: true,
                        matched_pattern: Some(pattern_key(&p)),
                        reason: "allowlist matched".to_string(),
                    });
                }
            }
        }
        // most specific suffix
        let mut best: Option<(usize, NormalizedPattern)> = None;
        for rule in &self.rules {
            let p = normalize_pattern(&rule.pattern).map_err(|reason| {
                DomainResolutionError::InvalidPolicy {
                    source: DomainPolicyConfigError::InvalidField {
                        field: "allowlist[].pattern".to_string(),
                        reason,
                    },
                }
            })?;
            if let NormalizedPattern::SuffixWildcard { ref suffix, labels } = p {
                let is_match = normalized_domain == *suffix
                    || normalized_domain.ends_with(&format!(".{suffix}"));
                if is_match {
                    let replace = match &best {
                        None => true,
                        Some((best_labels, _)) => labels > *best_labels,
                    };
                    if replace {
                        best = Some((labels, p));
                    }
                }
            }
        }
        if let Some((_, p)) = best {
            return Ok(AllowlistDecision {
                allowed: true,
                matched_pattern: Some(pattern_key(&p)),
                reason: "allowlist matched".to_string(),
            });
        }

        Ok(AllowlistDecision {
            allowed: false,
            matched_pattern: None,
            reason: "target not in allowlist".to_string(),
        })
    }
}
