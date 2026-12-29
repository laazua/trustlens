use domain_egress_policy::{
    DomainEgressPolicy, DomainEgressRule, DomainPolicyResolver, MatchKind,
};

fn rule(id: &str, pattern: &str, egress: &str) -> DomainEgressRule {
    DomainEgressRule {
        id: id.to_string(),
        pattern: pattern.to_string(),
        egress_binding_id: egress.to_string(),
    }
}

fn sample_policy() -> DomainEgressPolicy {
    DomainEgressPolicy {
        rules: vec![
            rule("r-a", "domain-a.example", "egress-a"),
            rule("r-b", "domain-b.example", "egress-b"),
        ],
        default_egress_binding_id: None,
    }
}

#[test]
fn exact_match_returns_bound_egress() {
    let policy = sample_policy();
    let r = policy.resolve("domain-a.example").unwrap();
    assert_eq!(r.egress_binding_id, "egress-a");
    assert_eq!(r.match_kind, MatchKind::Exact);
    assert_eq!(r.matched_rule_id.as_deref(), Some("r-a"));
    assert_eq!(r.matched_pattern.as_deref(), Some("domain-a.example"));
}

#[test]
fn different_domains_resolve_to_different_egress() {
    let policy = sample_policy();
    let a = policy.resolve("domain-a.example").unwrap();
    let b = policy.resolve("domain-b.example").unwrap();
    assert_eq!(a.egress_binding_id, "egress-a");
    assert_eq!(b.egress_binding_id, "egress-b");
    assert_ne!(a.egress_binding_id, b.egress_binding_id);
}

#[test]
fn same_domain_resolves_consistently() {
    let policy = sample_policy();
    let r1 = policy.resolve("domain-a.example").unwrap();
    let r2 = policy.resolve("domain-a.example").unwrap();
    assert_eq!(r1, r2);
}

#[test]
fn suffix_wildcard_matches_subdomain() {
    let policy = DomainEgressPolicy {
        rules: vec![rule("r2", "*.example.com", "eg-b")],
        default_egress_binding_id: None,
    };
    let r = policy.resolve("foo.example.com").unwrap();
    assert_eq!(r.egress_binding_id, "eg-b");
    assert_eq!(r.match_kind, MatchKind::SuffixWildcard);
    assert_eq!(r.matched_rule_id.as_deref(), Some("r2"));
}

#[test]
fn exact_match_has_priority_over_suffix() {
    let policy = DomainEgressPolicy {
        rules: vec![
            rule("r-suffix", "*.example.com", "eg-b"),
            rule("r-exact", "api.example.com", "eg-a"),
        ],
        default_egress_binding_id: None,
    };
    let r = policy.resolve("api.example.com").unwrap();
    assert_eq!(r.egress_binding_id, "eg-a");
    assert_eq!(r.match_kind, MatchKind::Exact);
}

#[test]
fn longest_suffix_wins() {
    let policy = DomainEgressPolicy {
        rules: vec![
            rule("r-wide", "*.example.com", "eg-wide"),
            rule("r-narrow", "*.api.example.com", "eg-narrow"),
        ],
        default_egress_binding_id: None,
    };
    let r = policy.resolve("v1.api.example.com").unwrap();
    assert_eq!(r.egress_binding_id, "eg-narrow");
    assert_eq!(r.match_kind, MatchKind::SuffixWildcard);
    assert_eq!(r.matched_rule_id.as_deref(), Some("r-narrow"));
}

#[test]
fn matching_is_case_insensitive_and_trims_trailing_dot() {
    let policy = sample_policy();
    let r = policy.resolve("DOMAIN-A.EXAMPLE.").unwrap();
    assert_eq!(r.egress_binding_id, "egress-a");
    assert_eq!(r.match_kind, MatchKind::Exact);
}

#[test]
fn no_match_without_default_is_rejected() {
    let policy = sample_policy();
    let err = policy.resolve("unknown.example").unwrap_err();
    match err {
        domain_egress_policy::DomainResolutionError::NoMatch { domain } => {
            assert_eq!(domain, "unknown.example")
        }
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn explicit_default_used_when_no_rule_matches() {
    let policy = DomainEgressPolicy {
        rules: vec![rule("r-a", "domain-a.example", "egress-a")],
        default_egress_binding_id: Some("eg-default".to_string()),
    };
    let r = policy.resolve("other.example").unwrap();
    assert_eq!(r.egress_binding_id, "eg-default");
    assert_eq!(r.match_kind, MatchKind::Default);
    assert_eq!(r.matched_rule_id, None);
    assert_eq!(r.matched_pattern, None);
}

#[test]
fn invalid_domain_is_rejected() {
    let policy = sample_policy();
    for bad in [
        "",
        "   ",
        "https://example.com",
        "example.com/path",
        "example.com:443",
        "exa mple.com",
    ] {
        let err = policy.resolve(bad).unwrap_err();
        match err {
            domain_egress_policy::DomainResolutionError::InvalidDomain { .. } => {}
            other => panic!("expected InvalidDomain for {bad:?}, got {other:?}"),
        }
    }
}
