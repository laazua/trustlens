use domain_egress_policy::{
    DomainEgressPolicy, DomainEgressRule, DomainResolutionError, EgressSelector, MatchKind,
    SelectionRequest, SelectionResult,
};

fn policy() -> DomainEgressPolicy {
    DomainEgressPolicy {
        rules: vec![
            DomainEgressRule {
                id: "exact".to_string(),
                pattern: "api.example.com".to_string(),
                egress_binding_id: "egress-a".to_string(),
            },
            DomainEgressRule {
                id: "wild".to_string(),
                pattern: "*.example.com".to_string(),
                egress_binding_id: "egress-b".to_string(),
            },
        ],
        default_egress_binding_id: Some("egress-default".to_string()),
    }
}

#[test]
fn selects_ordered_candidates_for_matching_rule() {
    let p = policy();
    let res = p.select(&SelectionRequest::new("api.example.com")).unwrap();
    assert_eq!(res.candidates, vec!["egress-a".to_string()]);
    assert_eq!(res.matched_rule_id.as_deref(), Some("exact"));
    assert_eq!(res.match_kind, MatchKind::Exact);

    let res2 = p.select(&SelectionRequest::new("www.example.com")).unwrap();
    assert_eq!(res2.candidates, vec!["egress-b".to_string()]);
    assert_eq!(res2.match_kind, MatchKind::SuffixWildcard);
}

#[test]
fn no_match_fails_closed() {
    let p = DomainEgressPolicy {
        rules: vec![],
        default_egress_binding_id: None,
    };
    let err = p.select(&SelectionRequest::new("example.com")).unwrap_err();
    assert!(matches!(err, DomainResolutionError::NoMatch { .. }));
}

struct FixedSelector;
impl EgressSelector for FixedSelector {
    fn select(&self, _req: &SelectionRequest) -> Result<SelectionResult, DomainResolutionError> {
        Ok(SelectionResult {
            candidates: vec!["egress-x".to_string(), "egress-y".to_string()],
            matched_rule_id: Some("custom".to_string()),
            match_kind: MatchKind::Default,
        })
    }
}

#[test]
fn custom_selector_can_replace_default() {
    let s = FixedSelector;
    let res = s.select(&SelectionRequest::new("any.example")).unwrap();
    assert_eq!(
        res.candidates,
        vec!["egress-x".to_string(), "egress-y".to_string()]
    );
}
