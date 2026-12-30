use crate::model::{GeoNode, GeoRule, GeoSelection};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GeoPolicyError {
    InvalidField { field: String, reason: String },
    NoMatch,
}

impl std::fmt::Display for GeoPolicyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidField { field, reason } => write!(f, "invalid field `{field}`: {reason}"),
            Self::NoMatch => write!(f, "no egress node matches geo rule"),
        }
    }
}

impl std::error::Error for GeoPolicyError {}

pub trait GeoSelector: Send + Sync {
    fn select(&self, nodes: &[GeoNode], rule: &GeoRule) -> Result<GeoSelection, GeoPolicyError>;
}

#[derive(Debug, Default, Clone)]
pub struct DefaultGeoSelector;

impl GeoSelector for DefaultGeoSelector {
    fn select(&self, nodes: &[GeoNode], rule: &GeoRule) -> Result<GeoSelection, GeoPolicyError> {
        let rule_country = normalize_country(&rule.country_code, "rule.country_code")?;
        let rule_region = normalize_region(&rule.region, "rule.region")?;

        let mut matched = Vec::new();
        for node in nodes {
            if node.id.trim().is_empty() {
                return Err(GeoPolicyError::InvalidField {
                    field: "node.id".to_string(),
                    reason: "must not be empty".to_string(),
                });
            }
            let node_country = normalize_country(&node.country_code, "node.country_code")?;
            let node_region = normalize_region(&node.region, "node.region")?;
            if node_country != rule_country {
                continue;
            }
            if let Some(ref rr) = rule_region {
                match node_region {
                    Some(nr) if nr == *rr => {}
                    _ => continue,
                }
            }
            matched.push(node.id.clone());
        }

        if matched.is_empty() {
            return Err(GeoPolicyError::NoMatch);
        }
        Ok(GeoSelection {
            matched_node_ids: matched,
        })
    }
}

fn normalize_country(raw: &str, field: &str) -> Result<String, GeoPolicyError> {
    let v = raw.trim();
    if v.len() != 2 || !v.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err(GeoPolicyError::InvalidField {
            field: field.to_string(),
            reason: "must be a 2-letter country code".to_string(),
        });
    }
    Ok(v.to_ascii_uppercase())
}

fn normalize_region(raw: &Option<String>, field: &str) -> Result<Option<String>, GeoPolicyError> {
    match raw {
        None => Ok(None),
        Some(v) => {
            let t = v.trim();
            if t.is_empty() {
                return Err(GeoPolicyError::InvalidField {
                    field: field.to_string(),
                    reason: "must not be empty when provided".to_string(),
                });
            }
            Ok(Some(t.to_ascii_lowercase()))
        }
    }
}
