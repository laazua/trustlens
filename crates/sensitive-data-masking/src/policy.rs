use crate::model::{LogField, MaskPolicy, MaskRule, MaskedLogRecord};
use std::collections::HashSet;
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum MaskingError {
    #[error("invalid masking policy")]
    InvalidPolicy,
}

impl MaskPolicy {
    pub fn validate(&self) -> Result<(), MaskingError> {
        let mut seen = HashSet::new();
        for (name, _) in &self.rules {
            if name.trim().is_empty() {
                return Err(MaskingError::InvalidPolicy);
            }
            if !seen.insert(name.clone()) {
                return Err(MaskingError::InvalidPolicy);
            }
        }
        Ok(())
    }
}

fn mask_ip(value: &str) -> String {
    if value.contains(':') {
        let head = value.split(':').next().unwrap_or("*");
        return format!("{}:*:*:*:*:*:*:*", head);
    }
    let mut parts = value.split('.');
    let first = parts.next().unwrap_or("*");
    if parts.next().is_some() {
        format!("{}.*.*.*", first)
    } else {
        "*.*.*.*".to_string()
    }
}

fn mask_token(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    if chars.len() <= 8 {
        return "***".to_string();
    }
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("****{}", tail)
}

fn apply_rule(rule: &MaskRule, value: &str) -> String {
    match rule {
        MaskRule::Ip => mask_ip(value),
        MaskRule::Token => mask_token(value),
    }
}

pub fn mask(policy: &MaskPolicy, fields: &[LogField]) -> Result<MaskedLogRecord, MaskingError> {
    policy.validate()?;
    let mut out = Vec::with_capacity(fields.len());
    for f in fields {
        let value = if let Some((_, rule)) = policy.rules.iter().find(|(k, _)| k == &f.key) {
            apply_rule(rule, &f.value)
        } else {
            f.value.clone()
        };
        out.push((f.key.clone(), value));
    }
    Ok(MaskedLogRecord { fields: out })
}
