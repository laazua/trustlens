use crate::config::{DnsPolicyConfig, DnsPolicyError, normalize_domain};
use crate::model::{DnsPolicyAction, DnsPolicyDecision};
use std::net::IpAddr;

pub fn decide(config: &DnsPolicyConfig, domain: &str) -> Result<DnsPolicyDecision, DnsPolicyError> {
    let rules = config.normalized_rules()?;
    let domain = normalize_domain(domain)
        .ok_or_else(|| DnsPolicyError::InvalidDomain(domain.to_string()))?;
    for (rule_domain, rule) in rules {
        if rule_domain == domain {
            let custom_addresses = match rule.action {
                DnsPolicyAction::Custom => rule
                    .custom_addresses
                    .iter()
                    .map(|a| {
                        a.parse::<IpAddr>()
                            .map_err(|_| DnsPolicyError::InvalidCustomAddresses(domain.clone()))
                    })
                    .collect::<Result<Vec<_>, _>>()?,
                _ => Vec::new(),
            };
            let reason = match rule.action {
                DnsPolicyAction::Allow => "matched_allow".to_string(),
                DnsPolicyAction::Block => "matched_block".to_string(),
                DnsPolicyAction::Custom => "matched_custom".to_string(),
            };
            return Ok(DnsPolicyDecision {
                domain,
                matched: true,
                action: rule.action,
                reason,
                custom_addresses,
            });
        }
    }
    let reason = match config.default_action {
        DnsPolicyAction::Allow => "default_allow".to_string(),
        DnsPolicyAction::Block => "default_block".to_string(),
        DnsPolicyAction::Custom => "default_custom_invalid".to_string(),
    };
    // default custom is not supported as safe default; fail closed
    if config.default_action == DnsPolicyAction::Custom {
        return Err(DnsPolicyError::InvalidCustomAddresses(
            "default".to_string(),
        ));
    }
    Ok(DnsPolicyDecision {
        domain,
        matched: false,
        action: config.default_action,
        reason,
        custom_addresses: Vec::new(),
    })
}

use crate::model::{DomainAccessAction, DomainAccessDecision, DomainAccessPolicy};

pub fn evaluate_access(
    config: &DomainAccessPolicy,
    domain: &str,
) -> Result<DomainAccessDecision, DnsPolicyError> {
    let rules = config.normalized_rules()?;
    let domain = normalize_domain(domain)
        .ok_or_else(|| DnsPolicyError::InvalidDomain(domain.to_string()))?;
    for (rule_domain, rule) in rules {
        if rule_domain == domain {
            let (action, reason) = match rule.action {
                DomainAccessAction::Allow => {
                    (DomainAccessAction::Allow, "matched_allow".to_string())
                }
                DomainAccessAction::Deny => (DomainAccessAction::Deny, "matched_deny".to_string()),
            };
            return Ok(DomainAccessDecision {
                domain,
                matched: true,
                action,
                reason,
            });
        }
    }
    let (action, reason) = match config.default_action {
        DomainAccessAction::Allow => (DomainAccessAction::Allow, "default_allow".to_string()),
        DomainAccessAction::Deny => (DomainAccessAction::Deny, "default_deny".to_string()),
    };
    Ok(DomainAccessDecision {
        domain,
        matched: false,
        action,
        reason,
    })
}
