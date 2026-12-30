use dns_privacy::{
    DnsCache, DnsOutcome, DnsPrivacyConfig, DnsPrivacyService, DnsQuery, DnsRecordType,
    DnsResolutionResult, DnsResolveError, EgressDnsResolver, InMemoryDnsCache,
    ProtectedDomainMatcher,
};
use domain_egress_policy::DomainEgressPolicy;
use egress_binding::{EgressBinding, EgressBindingsConfig, EgressKind};
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone)]
struct CountingResolver {
    calls: Arc<Mutex<Vec<String>>>,
    ip: IpAddr,
    fail: bool,
}
impl CountingResolver {
    fn ok(ip: &str) -> Self {
        Self {
            calls: Arc::new(Mutex::new(vec![])),
            ip: ip.parse().unwrap(),
            fail: false,
        }
    }
    fn failing() -> Self {
        Self {
            calls: Arc::new(Mutex::new(vec![])),
            ip: "0.0.0.0".parse().unwrap(),
            fail: true,
        }
    }
    fn count(&self) -> usize {
        self.calls.lock().unwrap().len()
    }
}
impl EgressDnsResolver for CountingResolver {
    fn resolve(&self, _egress_id: &str, query: &DnsQuery) -> Result<Vec<IpAddr>, DnsResolveError> {
        self.calls.lock().unwrap().push(query.domain.clone());
        if self.fail {
            return Err(DnsResolveError::Failed);
        }
        Ok(vec![self.ip])
    }
}

fn service(resolver: Arc<dyn EgressDnsResolver>, cache: Arc<dyn DnsCache>) -> DnsPrivacyService {
    let matcher = ProtectedDomainMatcher::new(&DnsPrivacyConfig {
        protected_domains: vec!["a.test".into(), "b.test".into()],
    })
    .unwrap();
    let policy = Arc::new(DomainEgressPolicy {
        rules: vec![],
        default_egress_binding_id: Some("eg1".into()),
    });
    let bindings = Arc::new(EgressBindingsConfig {
        bindings: vec![EgressBinding {
            id: "eg1".into(),
            kind: EgressKind::HttpProxy,
            endpoint: "http://127.0.0.1:1".into(),
            enabled: true,
        }],
    });
    DnsPrivacyService::with_cache(matcher, policy, bindings, resolver, cache)
}

#[test]
fn isolates_cache_by_domain() {
    let r = Arc::new(CountingResolver::ok("1.1.1.1"));
    let cache = Arc::new(InMemoryDnsCache::new(Duration::from_secs(60)));
    let svc = service(r.clone(), cache);

    let a = DnsQuery {
        domain: "a.test".into(),
        record_type: DnsRecordType::A,
    };
    let b = DnsQuery {
        domain: "b.test".into(),
        record_type: DnsRecordType::A,
    };
    let r1 = svc.handle_query(&a).unwrap();
    let r2 = svc.handle_query(&b).unwrap();
    let r1b = svc.handle_query(&a).unwrap(); // cache hit

    assert!(
        matches!(r1, DnsOutcome::Intercepted(DnsResolutionResult { ref addresses, .. }) if addresses == &vec!["1.1.1.1".parse::<IpAddr>().unwrap()])
    );
    assert!(matches!(r2, DnsOutcome::Intercepted(_)));
    assert_eq!(r.count(), 2, "a once, b once, a cache hit");
    assert_eq!(r1, r1b);
}

#[test]
fn expires_cache_entry() {
    let r = Arc::new(CountingResolver::ok("1.1.1.1"));
    let cache = Arc::new(InMemoryDnsCache::new(Duration::from_millis(10)));
    let svc = service(r.clone(), cache);
    let a = DnsQuery {
        domain: "a.test".into(),
        record_type: DnsRecordType::A,
    };
    svc.handle_query(&a).unwrap();
    std::thread::sleep(Duration::from_millis(30));
    svc.handle_query(&a).unwrap();
    assert_eq!(r.count(), 2, "expired entry should trigger re-resolve");
}

#[test]
fn isolates_cache_by_record_type() {
    let r = Arc::new(CountingResolver::ok("1.1.1.1"));
    let cache = Arc::new(InMemoryDnsCache::new(Duration::from_secs(60)));
    let svc = service(r.clone(), cache);
    let a = DnsQuery {
        domain: "a.test".into(),
        record_type: DnsRecordType::A,
    };
    let aaaa = DnsQuery {
        domain: "a.test".into(),
        record_type: DnsRecordType::AAAA,
    };
    svc.handle_query(&a).unwrap();
    svc.handle_query(&aaaa).unwrap();
    svc.handle_query(&a).unwrap();
    svc.handle_query(&aaaa).unwrap();
    assert_eq!(r.count(), 2, "A and AAAA must not share cache");
}

#[test]
fn does_not_cache_failures() {
    let r = Arc::new(CountingResolver::failing());
    let cache = Arc::new(InMemoryDnsCache::new(Duration::from_secs(60)));
    let svc = service(r.clone(), cache);
    let a = DnsQuery {
        domain: "a.test".into(),
        record_type: DnsRecordType::A,
    };
    assert!(svc.handle_query(&a).is_err());
    assert!(svc.handle_query(&a).is_err());
    assert_eq!(r.count(), 2, "failure must not be cached");
}
