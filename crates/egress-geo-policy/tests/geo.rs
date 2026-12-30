use egress_geo_policy::{
    DefaultGeoSelector, GeoNode, GeoPolicyError, GeoRule, GeoSelection, GeoSelector,
};

fn node(id: &str, country: &str, region: Option<&str>) -> GeoNode {
    GeoNode {
        id: id.into(),
        country_code: country.into(),
        region: region.map(|s| s.into()),
    }
}

#[test]
fn selects_by_country_case_insensitive() {
    let sel = DefaultGeoSelector;
    let nodes = vec![
        node("n1", "us", None),
        node("n2", "JP", None),
        node("n3", "Us", None),
    ];
    let rule = GeoRule {
        country_code: "US".into(),
        region: None,
    };
    let res = sel.select(&nodes, &rule).unwrap();
    assert_eq!(
        res.matched_node_ids,
        vec!["n1".to_string(), "n3".to_string()]
    );
}

#[test]
fn selects_by_country_and_region() {
    let sel = DefaultGeoSelector;
    let nodes = vec![
        node("n1", "US", Some("ca")),
        node("n2", "US", Some("ny")),
        node("n3", "US", None),
    ];
    let rule = GeoRule {
        country_code: "us".into(),
        region: Some("CA".into()),
    };
    let res = sel.select(&nodes, &rule).unwrap();
    assert_eq!(res.matched_node_ids, vec!["n1".to_string()]);
}

#[test]
fn no_match_fails_closed() {
    let sel = DefaultGeoSelector;
    let nodes = vec![node("n1", "US", None)];
    let rule = GeoRule {
        country_code: "JP".into(),
        region: None,
    };
    let err = sel.select(&nodes, &rule).unwrap_err();
    assert_eq!(err, GeoPolicyError::NoMatch);
}

#[test]
fn rejects_invalid_codes_and_empty_id() {
    let sel = DefaultGeoSelector;
    let nodes = vec![node("n1", "USA", None)];
    let rule = GeoRule {
        country_code: "US".into(),
        region: None,
    };
    let err = sel.select(&nodes, &rule).unwrap_err();
    assert!(
        matches!(err, GeoPolicyError::InvalidField { ref field, .. } if field == "node.country_code")
    );

    let nodes = vec![node("n1", "US", None)];
    let rule = GeoRule {
        country_code: "U1".into(),
        region: None,
    };
    let err = sel.select(&nodes, &rule).unwrap_err();
    assert!(
        matches!(err, GeoPolicyError::InvalidField { ref field, .. } if field == "rule.country_code")
    );

    let nodes = vec![node("", "US", None)];
    let rule = GeoRule {
        country_code: "US".into(),
        region: None,
    };
    let err = sel.select(&nodes, &rule).unwrap_err();
    assert!(matches!(err, GeoPolicyError::InvalidField { ref field, .. } if field == "node.id"));
}

struct FixedSelector;
impl GeoSelector for FixedSelector {
    fn select(&self, _nodes: &[GeoNode], _rule: &GeoRule) -> Result<GeoSelection, GeoPolicyError> {
        Ok(GeoSelection {
            matched_node_ids: vec!["fixed".into()],
        })
    }
}

#[test]
fn custom_selector_can_replace_default() {
    let sel = FixedSelector;
    let res = sel
        .select(
            &[],
            &GeoRule {
                country_code: "US".into(),
                region: None,
            },
        )
        .unwrap();
    assert_eq!(res.matched_node_ids, vec!["fixed".to_string()]);
}
