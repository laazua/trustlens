use sensitive_data_masking::{LogField, MaskPolicy, MaskRule, mask};

fn p(rules: Vec<(&str, MaskRule)>) -> MaskPolicy {
    MaskPolicy {
        rules: rules.into_iter().map(|(k, r)| (k.to_string(), r)).collect(),
    }
}
fn f(key: &str, value: &str) -> LogField {
    LogField {
        key: key.into(),
        value: value.into(),
    }
}

#[test]
fn masks_ip_and_token() {
    let policy = p(vec![("ip", MaskRule::Ip), ("token", MaskRule::Token)]);
    let out = mask(
        &policy,
        &[
            f("ip", "192.168.1.10"),
            f("token", "abcd1234wxyz"),
            f("event", "login"),
        ],
    )
    .unwrap();
    assert_eq!(out.fields[0].0, "ip");
    assert_eq!(out.fields[0].1, "192.*.*.*");
    assert_ne!(out.fields[0].1, "192.168.1.10");
    assert_eq!(out.fields[1].0, "token");
    assert!(out.fields[1].1.ends_with("wxyz"));
    assert!(out.fields[1].1.contains('*'));
    assert_ne!(out.fields[1].1, "abcd1234wxyz");
    assert_eq!(out.fields[2], ("event".into(), "login".into()));
}

#[test]
fn masks_ipv6_and_short_token() {
    let policy = p(vec![("ip", MaskRule::Ip), ("token", MaskRule::Token)]);
    let out = mask(&policy, &[f("ip", "2001:db8::1"), f("token", "short")]).unwrap();
    assert!(out.fields[0].1.starts_with("2001:"));
    assert!(out.fields[0].1.contains('*'));
    assert_ne!(out.fields[0].1, "2001:db8::1");
    assert_eq!(out.fields[1].1, "***");
}

#[test]
fn different_fields_use_different_rules() {
    let policy = p(vec![("src_ip", MaskRule::Ip), ("api_key", MaskRule::Token)]);
    let out = mask(
        &policy,
        &[f("src_ip", "10.0.0.1"), f("api_key", "secret9876")],
    )
    .unwrap();
    assert_eq!(out.fields[0].1, "10.*.*.*");
    assert!(out.fields[1].1.ends_with("9876"));
}

#[test]
fn rejects_invalid_policy() {
    let empty = p(vec![("", MaskRule::Ip)]);
    assert!(empty.validate().is_err());
    assert!(mask(&empty, &[f("ip", "1.2.3.4")]).is_err());
    let dup = p(vec![("ip", MaskRule::Ip), ("ip", MaskRule::Token)]);
    assert!(dup.validate().is_err());
    assert!(mask(&dup, &[f("ip", "1.2.3.4")]).is_err());
}
