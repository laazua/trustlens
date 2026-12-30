use crate::error::DomainPolicyConfigError;
use crate::model::DomainEgressPolicy;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NormalizedPattern {
    Exact(String),
    SuffixWildcard { suffix: String, labels: usize },
}

pub fn validate_policy(policy: &DomainEgressPolicy) -> Result<(), DomainPolicyConfigError> {
    let mut seen = std::collections::HashSet::new();
    let mut seen_ids = std::collections::HashSet::new();
    for rule in &policy.rules {
        if rule.id.trim().is_empty() {
            return Err(invalid("rules[].id", "must not be empty"));
        }
        if !seen_ids.insert(rule.id.clone()) {
            return Err(invalid(
                "rules[].id",
                &format!("duplicate rule id `{}`", rule.id),
            ));
        }
        if rule.egress_binding_id.trim().is_empty() {
            return Err(invalid("rules[].egress_binding_id", "must not be empty"));
        }
        let normalized = normalize_pattern(&rule.pattern)
            .map_err(|reason| invalid("rules[].pattern", &reason))?;
        let key = pattern_key(&normalized);
        if !seen.insert(key.clone()) {
            return Err(DomainPolicyConfigError::DuplicatePattern { pattern: key });
        }
    }
    if let Some(default_id) = &policy.default_egress_binding_id {
        if default_id.trim().is_empty() {
            return Err(invalid("default_egress_binding_id", "must not be empty"));
        }
    }
    Ok(())
}

pub fn normalize_domain(input: &str) -> Result<String, String> {
    let s = input.trim().trim_end_matches('.').to_ascii_lowercase();
    if s.is_empty() {
        return Err("must not be empty".to_string());
    }
    if s.chars().any(|c| c.is_whitespace()) {
        return Err("must not contain whitespace".to_string());
    }
    if s.contains("://") || s.contains('/') {
        return Err("must not contain scheme or path".to_string());
    }
    if s.contains(':') {
        return Err("must not contain port".to_string());
    }
    if s.starts_with('.') || s.contains("..") {
        return Err("invalid domain format".to_string());
    }
    if !is_valid_domain_labels(&s) {
        return Err("invalid domain format".to_string());
    }
    Ok(s)
}

pub fn normalize_pattern(input: &str) -> Result<NormalizedPattern, String> {
    let raw = input.trim().trim_end_matches('.').to_ascii_lowercase();
    if raw.is_empty() {
        return Err("must not be empty".to_string());
    }
    if raw.chars().any(|c| c.is_whitespace()) {
        return Err("must not contain whitespace".to_string());
    }
    if raw.contains("://") || raw.contains('/') || raw.contains(':') {
        return Err("must be a domain pattern, not URL/host:port".to_string());
    }
    if let Some(suffix) = raw.strip_prefix("*.") {
        if suffix.is_empty()
            || suffix.starts_with('.')
            || suffix.contains('*')
            || suffix.contains("..")
        {
            return Err("invalid wildcard pattern".to_string());
        }
        if !is_valid_domain_labels(suffix) {
            return Err("invalid wildcard pattern".to_string());
        }
        let labels = suffix.split('.').count();
        return Ok(NormalizedPattern::SuffixWildcard {
            suffix: suffix.to_string(),
            labels,
        });
    }
    if raw.contains('*') {
        return Err("unsupported wildcard pattern".to_string());
    }
    let domain = normalize_domain(&raw)?;
    Ok(NormalizedPattern::Exact(domain))
}

pub fn pattern_key(p: &NormalizedPattern) -> String {
    match p {
        NormalizedPattern::Exact(s) => s.clone(),
        NormalizedPattern::SuffixWildcard { suffix, .. } => format!("*.{suffix}"),
    }
}

fn is_valid_domain_labels(s: &str) -> bool {
    let labels: Vec<&str> = s.split('.').collect();
    if labels.len() < 2 {
        return false;
    }
    labels.iter().all(|l| {
        !l.is_empty()
            && l.len() <= 63
            && !l.starts_with('-')
            && !l.ends_with('-')
            && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    })
}

fn invalid(field: &str, reason: &str) -> DomainPolicyConfigError {
    DomainPolicyConfigError::InvalidField {
        field: field.to_string(),
        reason: reason.to_string(),
    }
}
