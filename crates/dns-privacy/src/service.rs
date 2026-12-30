use crate::config::ProtectedDomainMatcher;
use crate::error::DnsPrivacyError;
use crate::model::{DnsOutcome, DnsQuery, DnsRecordType, DnsResolutionResult};
use crate::resolver::EgressDnsResolver;
use domain_egress_policy::{DomainPolicyResolver, DomainResolutionError};
use egress_binding::{BindingResolver, BindingSelectionError};
use std::sync::Arc;

pub struct DnsPrivacyService {
    matcher: ProtectedDomainMatcher,
    policy: Arc<dyn DomainPolicyResolver + Send + Sync>,
    bindings: Arc<dyn BindingResolver + Send + Sync>,
    resolver: Arc<dyn EgressDnsResolver>,
}

impl DnsPrivacyService {
    pub fn new(
        matcher: ProtectedDomainMatcher,
        policy: Arc<dyn DomainPolicyResolver + Send + Sync>,
        bindings: Arc<dyn BindingResolver + Send + Sync>,
        resolver: Arc<dyn EgressDnsResolver>,
    ) -> Self {
        Self {
            matcher,
            policy,
            bindings,
            resolver,
        }
    }

    pub fn handle_query(&self, query: &DnsQuery) -> Result<DnsOutcome, DnsPrivacyError> {
        match query.record_type {
            DnsRecordType::A | DnsRecordType::AAAA => {}
            DnsRecordType::Other(_) => return Err(DnsPrivacyError::UnsupportedQueryType),
        }
        let protected = self.matcher.is_protected(&query.domain)?;
        if !protected {
            return Ok(DnsOutcome::NotIntercepted);
        }
        let resolution = self.policy.resolve(&query.domain).map_err(|e| match e {
            DomainResolutionError::NoMatch { .. } => DnsPrivacyError::NoEgressBinding,
            DomainResolutionError::InvalidDomain { .. } => DnsPrivacyError::InvalidQuery,
            DomainResolutionError::InvalidPolicy { .. } => DnsPrivacyError::InvalidPolicy,
        })?;
        self.bindings
            .resolve(&resolution.egress_binding_id)
            .map_err(|e| match e {
                BindingSelectionError::NotFound { .. } | BindingSelectionError::Disabled { .. } => {
                    DnsPrivacyError::EgressUnavailable
                }
                BindingSelectionError::InvalidConfig { .. } => DnsPrivacyError::InvalidPolicy,
            })?;
        let addresses = self
            .resolver
            .resolve(&resolution.egress_binding_id, query)
            .map_err(|_| DnsPrivacyError::ResolveFailed)?;
        if addresses.is_empty() {
            return Err(DnsPrivacyError::ResolveFailed);
        }
        Ok(DnsOutcome::Intercepted(DnsResolutionResult {
            egress_binding_id: resolution.egress_binding_id,
            addresses,
        }))
    }
}
