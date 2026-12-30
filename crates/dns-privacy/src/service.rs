use crate::cache::{DnsCache, DnsCacheKey};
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
    cache: Option<Arc<dyn DnsCache>>,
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
            cache: None,
        }
    }

    pub fn with_cache(
        matcher: ProtectedDomainMatcher,
        policy: Arc<dyn DomainPolicyResolver + Send + Sync>,
        bindings: Arc<dyn BindingResolver + Send + Sync>,
        resolver: Arc<dyn EgressDnsResolver>,
        cache: Arc<dyn DnsCache>,
    ) -> Self {
        Self {
            matcher,
            policy,
            bindings,
            resolver,
            cache: Some(cache),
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
        let cache_key = DnsCacheKey::new(&query.domain, query.record_type);
        if let (Some(cache), Some(key)) = (&self.cache, &cache_key) {
            if let Some(addresses) = cache.get(key) {
                let resolution = self.policy.resolve(&query.domain).map_err(|e| match e {
                    DomainResolutionError::NoMatch { .. } => DnsPrivacyError::NoEgressBinding,
                    DomainResolutionError::InvalidDomain { .. } => DnsPrivacyError::InvalidQuery,
                    DomainResolutionError::InvalidPolicy { .. } => DnsPrivacyError::InvalidPolicy,
                })?;
                return Ok(DnsOutcome::Intercepted(DnsResolutionResult {
                    egress_binding_id: resolution.egress_binding_id,
                    addresses,
                }));
            }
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
        if let (Some(cache), Some(key)) = (&self.cache, cache_key) {
            cache.put(key, addresses.clone());
        }
        Ok(DnsOutcome::Intercepted(DnsResolutionResult {
            egress_binding_id: resolution.egress_binding_id,
            addresses,
        }))
    }
}
