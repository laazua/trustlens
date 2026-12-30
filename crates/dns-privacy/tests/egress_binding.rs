use dns_privacy::{
    DnsOutcome, DnsPrivacyConfig, DnsPrivacyError, DnsPrivacyService, DnsQuery, DnsRecordType,
    DnsResolveError, EgressDnsResolver, ProtectedDomainMatcher,
};
use domain_egress_policy::{DomainEgressPolicy, DomainEgressRule};
use egress_binding::{EgressBinding, EgressBindingsConfig, EgressKind};
use std::net::IpAddr;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
enum Mode {
    Ok(Vec<IpAddr>),
    Err,
    Empty,
}

struct FakeDnsResolver {
    calls: Mutex<Vec<(String, String)>>,
    mode: Mode,
}

impl FakeDnsResolver {
    fn ok(ip: &str) -> Self {
        Self {
            calls: Mutex::new(vec![]),
            mode: Mode::Ok(vec![ip.parse().unwrap()]),
        }
    }
    fn err() -> Self {
        Self {
            calls: Mutex::new(vec![]),
            mode: Mode::Err,
        }
    }
    fn empty() -> Self {
        Self {
            calls: Mutex::new(vec![]),
            mode: Mode::Empty,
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
        match &self.mode {
            Mode::Ok(v) => Ok(v.clone()),
            Mode::Err => Err(DnsResolveError::Failed),
            Mode::Empty => Ok(vec![]),
        }
    }
}

fn policy_multi() -> DomainEgressPolicy {
    DomainEgressPolicy {
        rules: vec![
            DomainEgressRule {
                id: "r-a".into(),
                pattern: "a.example.com".into(),
                egress_binding_id: "eg-a".into(),
            },
            DomainEgressRule {
                id: "r-b".into(),
                pattern: "b.example.com".into(),
                egress_binding_id: "eg-b".into(),
            },
        ],
        default_egress_binding_id: Some("eg-default".into()),
    }
}

fn bindings_multi() -> EgressBindingsConfig {
    EgressBindingsConfig {
        bindings: vec![
            EgressBinding {
                id: "eg-a".into(),
                kind: EgressKind::HttpProxy,
                endpoint: "http://127.0.0.1:1".into(),
                enabled: true,
            },
            EgressBinding {
                id: "eg-b".into(),
                kind: EgressKind::HttpProxy,
                endpoint: "http://127.0.0.1:2".into(),
                enabled: true,
            },
            EgressBinding {
                id: "eg-default".into(),
                kind: EgressKind::HttpProxy,
                endpoint: "http://127.0.0.1:3".into(),
                enabled: true,
            },
        ],
    }
}

fn mk_service(
    protected: &[&str],
    policy: DomainEgressPolicy,
    bindings: EgressBindingsConfig,
    resolver: Arc<FakeDnsResolver>,
) -> DnsPrivacyService {
    let cfg = DnsPrivacyConfig {
        protected_domains: protected.iter().map(|s| s.to_string()).collect(),
    };
    let matcher = ProtectedDomainMatcher::new(&cfg).unwrap();
    DnsPrivacyService::new(matcher, Arc::new(policy), Arc::new(bindings), resolver)
}

#[test]
fn different_domains_use_their_own_egress_bindings() {
    let resolver = Arc::new(FakeDnsResolver::ok("1.1.1.1"));
    let svc = mk_service(
        &["a.example.com", "b.example.com"],
        policy_multi(),
        bindings_multi(),
        resolver.clone(),
    );
    let a = svc
        .handle_query(&DnsQuery {
            domain: "a.example.com".into(),
            record_type: DnsRecordType::A,
        })
        .unwrap();
    let b = svc
        .handle_query(&DnsQuery {
            domain: "b.example.com".into(),
            record_type: DnsRecordType::A,
        })
        .unwrap();
    match (a, b) {
        (DnsOutcome::Intercepted(ra), DnsOutcome::Intercepted(rb)) => {
            assert_eq!(ra.egress_binding_id, "eg-a");
            assert_eq!(rb.egress_binding_id, "eg-b");
        }
        _ => panic!("expected intercepted"),
    }
    assert_eq!(
        resolver.calls(),
        vec![
            ("eg-a".into(), "a.example.com".into()),
            ("eg-b".into(), "b.example.com".into()),
        ]
    );
}

#[test]
fn default_policy_egress_is_used_consistently() {
    let resolver = Arc::new(FakeDnsResolver::ok("2.2.2.2"));
    let svc = mk_service(
        &["other.example.com"],
        policy_multi(),
        bindings_multi(),
        resolver.clone(),
    );
    let out = svc
        .handle_query(&DnsQuery {
            domain: "other.example.com".into(),
            record_type: DnsRecordType::A,
        })
        .unwrap();
    match out {
        DnsOutcome::Intercepted(r) => assert_eq!(r.egress_binding_id, "eg-default"),
        _ => panic!("expected intercepted"),
    }
    assert_eq!(
        resolver.calls(),
        vec![("eg-default".into(), "other.example.com".into())]
    );
}

#[test]
fn protected_domain_without_policy_match_fails_closed() {
    let resolver = Arc::new(FakeDnsResolver::ok("1.1.1.1"));
    let policy = DomainEgressPolicy {
        rules: vec![],
        default_egress_binding_id: None,
    };
    let svc = mk_service(
        &["secret.example.com"],
        policy,
        bindings_multi(),
        resolver.clone(),
    );
    let err = svc
        .handle_query(&DnsQuery {
            domain: "secret.example.com".into(),
            record_type: DnsRecordType::A,
        })
        .unwrap_err();
    assert_eq!(err, DnsPrivacyError::NoEgressBinding);
    assert!(resolver.calls().is_empty());
}

#[test]
fn missing_or_disabled_egress_fails_closed() {
    let resolver = Arc::new(FakeDnsResolver::ok("1.1.1.1"));
    let policy = DomainEgressPolicy {
        rules: vec![],
        default_egress_binding_id: Some("eg-missing".into()),
    };
    let svc = mk_service(
        &["secret.example.com"],
        policy,
        bindings_multi(),
        resolver.clone(),
    );
    let err = svc
        .handle_query(&DnsQuery {
            domain: "secret.example.com".into(),
            record_type: DnsRecordType::A,
        })
        .unwrap_err();
    assert_eq!(err, DnsPrivacyError::EgressUnavailable);
    assert!(resolver.calls().is_empty());

    let resolver2 = Arc::new(FakeDnsResolver::ok("1.1.1.1"));
    let bindings = EgressBindingsConfig {
        bindings: vec![EgressBinding {
            id: "eg-a".into(),
            kind: EgressKind::HttpProxy,
            endpoint: "http://127.0.0.1:1".into(),
            enabled: false,
        }],
    };
    let policy2 = DomainEgressPolicy {
        rules: vec![],
        default_egress_binding_id: Some("eg-a".into()),
    };
    let svc2 = mk_service(
        &["secret.example.com"],
        policy2,
        bindings,
        resolver2.clone(),
    );
    let err2 = svc2
        .handle_query(&DnsQuery {
            domain: "secret.example.com".into(),
            record_type: DnsRecordType::A,
        })
        .unwrap_err();
    assert_eq!(err2, DnsPrivacyError::EgressUnavailable);
    assert!(resolver2.calls().is_empty());
}

#[test]
fn resolver_failure_or_empty_result_fails_closed() {
    let resolver = Arc::new(FakeDnsResolver::err());
    let svc = mk_service(
        &["a.example.com"],
        policy_multi(),
        bindings_multi(),
        resolver.clone(),
    );
    let err = svc
        .handle_query(&DnsQuery {
            domain: "a.example.com".into(),
            record_type: DnsRecordType::A,
        })
        .unwrap_err();
    assert_eq!(err, DnsPrivacyError::ResolveFailed);
    assert_eq!(resolver.calls().len(), 1);

    let resolver2 = Arc::new(FakeDnsResolver::empty());
    let svc2 = mk_service(
        &["a.example.com"],
        policy_multi(),
        bindings_multi(),
        resolver2.clone(),
    );
    let err2 = svc2
        .handle_query(&DnsQuery {
            domain: "a.example.com".into(),
            record_type: DnsRecordType::A,
        })
        .unwrap_err();
    assert_eq!(err2, DnsPrivacyError::ResolveFailed);
}

#[test]
fn error_display_does_not_leak_sensitive_info() {
    let sensitive = [
        "secret.example.com",
        "1.2.3.4",
        "user:pass",
        "127.0.0.1:3128",
    ];
    let errors = [
        DnsPrivacyError::InvalidQuery,
        DnsPrivacyError::UnsupportedQueryType,
        DnsPrivacyError::NoEgressBinding,
        DnsPrivacyError::EgressUnavailable,
        DnsPrivacyError::ResolveFailed,
        DnsPrivacyError::InvalidPolicy,
        DnsPrivacyError::InvalidConfig {
            field: "protected_domains".into(),
            reason: "bad".into(),
        },
    ];
    for e in errors {
        let msg = e.to_string().to_lowercase();
        for s in sensitive {
            assert!(!msg.contains(&s.to_lowercase()), "leaked `{s}` in `{msg}`");
        }
    }
}
