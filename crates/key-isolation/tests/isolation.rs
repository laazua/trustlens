use key_isolation::{BusinessRecord, IsolatedStores, IsolationError, IsolationPolicy, KeyRecord};

fn policy() -> IsolationPolicy {
    IsolationPolicy {
        key_store_id: "keys".into(),
        business_store_id: "business".into(),
    }
}

#[test]
fn separates_key_and_business_storage() {
    let mut stores = IsolatedStores::new(policy()).unwrap();
    stores
        .put_key(KeyRecord {
            id: "k1".into(),
            material: vec![1, 2, 3],
        })
        .unwrap();
    stores
        .put_business(BusinessRecord {
            id: "b1".into(),
            payload: "order".into(),
        })
        .unwrap();

    assert_eq!(stores.get_key("k1"), Some(&[1u8, 2, 3][..]));
    assert_eq!(stores.get_business("b1"), Some("order"));
    // no cross-mixing
    assert_eq!(stores.get_key("b1"), None);
    assert_eq!(stores.get_business("k1"), None);
}

#[test]
fn rejects_conflicting_or_empty_store_ids() {
    let same = IsolationPolicy {
        key_store_id: "same".into(),
        business_store_id: "same".into(),
    };
    assert_eq!(same.validate(), Err(IsolationError::InvalidConfig));
    assert!(IsolatedStores::new(same).is_err());

    let equiv = IsolationPolicy {
        key_store_id: " Keys ".into(),
        business_store_id: "keys".into(),
    };
    assert_eq!(equiv.validate(), Err(IsolationError::InvalidConfig));

    let empty = IsolationPolicy {
        key_store_id: "".into(),
        business_store_id: "business".into(),
    };
    assert_eq!(empty.validate(), Err(IsolationError::InvalidConfig));
}

#[test]
fn rejects_invalid_records() {
    let mut stores = IsolatedStores::new(policy()).unwrap();
    assert_eq!(
        stores.put_key(KeyRecord {
            id: "".into(),
            material: vec![1]
        }),
        Err(IsolationError::InvalidRecord)
    );
    assert_eq!(
        stores.put_key(KeyRecord {
            id: "k".into(),
            material: vec![]
        }),
        Err(IsolationError::InvalidRecord)
    );
    assert_eq!(
        stores.put_business(BusinessRecord {
            id: "".into(),
            payload: "x".into()
        }),
        Err(IsolationError::InvalidRecord)
    );
}
