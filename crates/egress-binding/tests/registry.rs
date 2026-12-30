use egress_binding::{EgressNodeRegistry, NodeRecord, NodeRegistryError, NodeStatus};

fn sample(id: &str, ip: &str) -> NodeRecord {
    NodeRecord {
        id: id.to_string(),
        endpoint: "http://proxy.example.com:8080".to_string(),
        egress_ip: ip.to_string(),
        status: NodeStatus::Enabled,
        country_code: None,
        region: None,
    }
}

#[test]
fn register_get_and_list_nodes() {
    let mut reg = EgressNodeRegistry::new();
    reg.register(sample("node-a", "203.0.113.10")).unwrap();
    reg.register(sample("node-b", "2001:db8::1")).unwrap();

    let got = reg.get("node-a").unwrap();
    assert_eq!(got.id, "node-a");
    assert_eq!(got.endpoint, "http://proxy.example.com:8080");
    assert_eq!(got.egress_ip, "203.0.113.10");
    assert_eq!(got.status, NodeStatus::Enabled);

    let list = reg.list();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].id, "node-a");
    assert_eq!(list[1].id, "node-b");
}

#[test]
fn rejects_invalid_and_duplicate_records() {
    let mut reg = EgressNodeRegistry::new();

    let mut bad = sample("node-a", "203.0.113.10");
    bad.id = "".to_string();
    let err = reg.register(bad).unwrap_err();
    assert!(matches!(err, NodeRegistryError::InvalidField { ref field, .. } if field == "id"));

    let mut bad = sample("node-a", "203.0.113.10");
    bad.endpoint = "   ".to_string();
    let err = reg.register(bad).unwrap_err();
    assert!(
        matches!(err, NodeRegistryError::InvalidField { ref field, .. } if field == "endpoint")
    );

    let mut bad = sample("node-a", "not-an-ip");
    let err = reg.register(bad).unwrap_err();
    assert!(
        matches!(err, NodeRegistryError::InvalidField { ref field, .. } if field == "egress_ip")
    );

    reg.register(sample("node-a", "203.0.113.10")).unwrap();
    let err = reg.register(sample("node-a", "203.0.113.11")).unwrap_err();
    assert_eq!(
        err,
        NodeRegistryError::DuplicateId {
            id: "node-a".to_string()
        }
    );
    // no silent overwrite
    assert_eq!(reg.get("node-a").unwrap().egress_ip, "203.0.113.10");
}

#[test]
fn updates_status_and_reports_missing_node() {
    let mut reg = EgressNodeRegistry::new();
    reg.register(sample("node-a", "203.0.113.10")).unwrap();

    reg.set_status("node-a", NodeStatus::Disabled).unwrap();
    assert_eq!(reg.get("node-a").unwrap().status, NodeStatus::Disabled);

    let err = reg.set_status("missing", NodeStatus::Disabled).unwrap_err();
    assert_eq!(
        err,
        NodeRegistryError::NotFound {
            id: "missing".to_string()
        }
    );

    let err = reg.get("missing").unwrap_err();
    assert_eq!(
        err,
        NodeRegistryError::NotFound {
            id: "missing".to_string()
        }
    );
}

#[test]
fn stores_optional_geo_metadata() {
    let mut reg = EgressNodeRegistry::new();
    let mut rec = sample("node-geo", "203.0.113.10");
    rec.country_code = Some("US".to_string());
    rec.region = Some("ca".to_string());
    reg.register(rec).unwrap();
    let got = reg.get("node-geo").unwrap();
    assert_eq!(got.country_code.as_deref(), Some("US"));
    assert_eq!(got.region.as_deref(), Some("ca"));

    let mut bad = sample("node-bad", "203.0.113.11");
    bad.country_code = Some("USA".to_string());
    let err = reg.register(bad).unwrap_err();
    assert!(
        matches!(err, NodeRegistryError::InvalidField { ref field, .. } if field == "country_code")
    );
}
