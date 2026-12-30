use dns_privacy::{
    DnsOutcome, DnsPrivacyConfig, DnsPrivacyError, DnsPrivacyService, DnsQuery, DnsRecordType,
    DnsResolveError, EgressDnsResolver, ProtectedDomainMatcher,
};
use domain_egress_policy::{DomainEgressPolicy, DomainEgressRule};
use egress_binding::{EgressBinding, EgressBindingsConfig, EgressKind};
use std::net::IpAddr;
use std::sync::{Arc, Mutex};

struct FakeDnsResolver {
    calls: Mutex<Vec<(String, String)>>,
    result: Result<Vec<IpAddr>, DnsResolveError>,
}

impl FakeDnsResolver {
    fn ok(ip: &str) -> Self {
        Self {
            calls: Mutex::new(vec![]),
            result: Ok(vec![ip.parse().unwrap()]),
        }
    }
    fn calls(&self) -> Vec<(String, String)> {
        self.calls.lock().unwrap().clone()
    }
}

impl EgressDnsResolver for FakeDnsResolver {
    fn resolve(&self, egress_id: &str, query: &DnsQuery) -> Result<Vec<IpAddr>, DnsResolveError> {
        self.calls
            .lock()
            .unwrap()
            .push((egress_id.to_string(), query.domain.clone()));
        self.result.clone()
    }
}

fn policy(default: &str) -> DomainEgressPolicy {
    DomainEgressPolicy {
        rules: vec![DomainEgressRule {
            id: "r1".to_string(),
            pattern: "example.com".to_string(),
            egress_binding_id: "eg-a".to_string(),
        }],
        default_egress_binding_id: Some(default.to_string()),
    }
}

fn bindings() -> EgressBindingsConfig {
    EgressBindingsConfig {
        bindings: vec![EgressBinding {
            id: "eg-a".to_string(),
            kind: EgressKind::HttpProxy,
            endpoint: "http://127.0.0.1:3128".to_string(),
            enabled: true,
        }],
    }
}

fn service(protected: &[&str], resolver: Arc<FakeDnsResolver>) -> DnsPrivacyService {
    let cfg = DnsPrivacyConfig {
        protected_domains: protected.iter().map(|s| s.to_string()).collect(),
    };
    let matcher = ProtectedDomainMatcher::new(&cfg).unwrap();
    DnsPrivacyService::new(
        matcher,
        Arc::new(policy("eg-a")),
        Arc::new(bindings()),
        resolver,
    )
}

#[test]
fn protected_exact_domain_is_intercepted_and_resolved_via_egress() {
    let resolver = Arc::new(FakeDnsResolver::ok("1.2.3.4"));
    let svc = service(&["example.com"], resolver.clone());
    let out = svc
        .handle_query(&DnsQuery {
            domain: "example.com".to_string(),
            record_type: DnsRecordType::A,
        })
        .unwrap();
    match out {
        DnsOutcome::Intercepted(r) => {
            assert_eq!(r.egress_binding_id, "eg-a");
            assert_eq!(r.addresses, vec!["1.2.3.4".parse::<IpAddr>().unwrap()]);
        }
        other => panic!("unexpected {other:?}"),
    }
    assert_eq!(
        resolver.calls(),
        vec![("eg-a".to_string(), "example.com".to_string())]
    );
}

#[test]
fn protected_wildcard_domain_is_intercepted() {
    let resolver = Arc::new(FakeDnsResolver::ok("1.2.3.4"));
    let svc = service(&["*.example.com"], resolver.clone());
    let out = svc
        .handle_query(&DnsQuery {
            domain: "api.example.com".to_string(),
            record_type: DnsRecordType::A,
        })
        .unwrap();
    assert!(matches!(out, DnsOutcome::Intercepted(_)));
    assert_eq!(resolver.calls().len(), 1);
}

#[test]
fn unprotected_domain_is_not_intercepted_and_resolver_not_called() {
    let resolver = Arc::new(FakeDnsResolver::ok("1.2.3.4"));
    let svc = service(&["example.com"], resolver.clone());
    let out = svc
        .handle_query(&DnsQuery {
            domain: "other.test".to_string(),
            record_type: DnsRecordType::A,
        })
        .unwrap();
    assert_eq!(out, DnsOutcome::NotIntercepted);
    assert!(resolver.calls().is_empty());
}

#[test]
fn case_and_trailing_dot_are_normalized() {
    let resolver = Arc::new(FakeDnsResolver::ok("1.2.3.4"));
    let svc = service(&["Example.COM."], resolver.clone());
    let out = svc
        .handle_query(&DnsQuery {
            domain: "EXAMPLE.com.".to_string(),
            record_type: DnsRecordType::A,
        })
        .unwrap();
    assert!(matches!(out, DnsOutcome::Intercepted(_)));
}

#[test]
fn invalid_domain_returns_invalid_query() {
    let resolver = Arc::new(FakeDnsResolver::ok("1.2.3.4"));
    let svc = service(&["example.com"], resolver.clone());
    let err = svc
        .handle_query(&DnsQuery {
            domain: "bad domain".to_string(),
            record_type: DnsRecordType::A,
        })
        .unwrap_err();
    assert_eq!(err, DnsPrivacyError::InvalidQuery);
    assert!(resolver.calls().is_empty());
}

#[test]
fn unsupported_record_type_rejected_before_resolution() {
    let resolver = Arc::new(FakeDnsResolver::ok("1.2.3.4"));
    let svc = service(&["example.com"], resolver.clone());
    let err = svc
        .handle_query(&DnsQuery {
            domain: "example.com".to_string(),
            record_type: DnsRecordType::Other(16), // TXT
        })
        .unwrap_err();
    assert_eq!(err, DnsPrivacyError::UnsupportedQueryType);
    assert!(resolver.calls().is_empty());
}

#[test]
fn aaaa_record_type_is_supported() {
    let resolver = Arc::new(FakeDnsResolver::ok("::1"));
    let svc = service(&["example.com"], resolver.clone());
    let out = svc
        .handle_query(&DnsQuery {
            domain: "example.com".to_string(),
            record_type: DnsRecordType::AAAA,
        })
        .unwrap();
    assert!(matches!(out, DnsOutcome::Intercepted(_)));
}
