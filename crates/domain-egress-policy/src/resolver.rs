use crate::error::DomainResolutionError;
use crate::model::{DomainEgressPolicy, EgressResolution, MatchKind};
use crate::validate::{normalize_domain, normalize_pattern, pattern_key, NormalizedPattern};

pub trait DomainPolicyResolver {
    fn resolve(&self, domain: &str) -> Result<EgressResolution, DomainResolutionError>;
}

impl DomainPolicyResolver for DomainEgressPolicy {
    fn resolve(&self, domain: &str) -> Result<EgressResolution, DomainResolutionError> {
        self.validate()
            .map_err(|source| DomainResolutionError::InvalidPolicy { source })?;

        let normalized_domain = normalize_domain(domain).map_err(|reason| {
            DomainResolutionError::InvalidDomain {
                domain: domain.to_string(),
                reason,
            }
        })?;

        // 精确匹配优先
        for rule in &self.rules {
            let p = normalize_pattern(&rule.pattern).map_err(|reason| {
                DomainResolutionError::InvalidPolicy {
                    source: crate::error::DomainPolicyConfigError::InvalidField {
                        field: "rules[].pattern".to_string(),
                        reason,
                    },
                }
            })?;
            if let NormalizedPattern::Exact(ref d) = p {
                if d == &normalized_domain {
                    return Ok(EgressResolution {
                        egress_binding_id: rule.egress_binding_id.clone(),
                        matched_rule_id: Some(rule.id.clone()),
                        match_kind: MatchKind::Exact,
                        matched_pattern: Some(pattern_key(&p)),
                    });
                }
            }
        }

        // 最具体后缀通配
        let mut best: Option<(usize, &crate::model::DomainEgressRule, NormalizedPattern)> = None;
        for rule in &self.rules {
            let p = normalize_pattern(&rule.pattern).map_err(|reason| {
                DomainResolutionError::InvalidPolicy {
                    source: crate::error::DomainPolicyConfigError::InvalidField {
                        field: "rules[].pattern".to_string(),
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
                        Some((best_labels, _, _)) => labels > *best_labels,
                    };
                    if replace {
                        best = Some((labels, rule, p));
                    }
                }
            }
        }
        if let Some((_, rule, p)) = best {
            return Ok(EgressResolution {
                egress_binding_id: rule.egress_binding_id.clone(),
                matched_rule_id: Some(rule.id.clone()),
                match_kind: MatchKind::SuffixWildcard,
                matched_pattern: Some(pattern_key(&p)),
            });
        }

        // 显式默认出口
        if let Some(default_id) = &self.default_egress_binding_id {
            return Ok(EgressResolution {
                egress_binding_id: default_id.clone(),
                matched_rule_id: None,
                match_kind: MatchKind::Default,
                matched_pattern: None,
            });
        }

        Err(DomainResolutionError::NoMatch {
            domain: normalized_domain,
        })
    }
}
