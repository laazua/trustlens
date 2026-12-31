use data_deletion::{DataRecord, DataStore, DeletionError, DeletionRequest};

fn rec(id: &str, scope: &str) -> DataRecord {
    DataRecord {
        id: id.into(),
        scope: scope.into(),
        payload: format!("p-{id}"),
    }
}

#[test]
fn deletes_by_id_and_scope() {
    let mut s = DataStore::new();
    s.put(rec("a1", "u1")).unwrap();
    s.put(rec("a2", "u1")).unwrap();
    s.put(rec("b1", "u2")).unwrap();

    let r = s.delete(DeletionRequest::ById { id: "a1".into() }).unwrap();
    assert_eq!(r.deleted_count, 1);
    assert!(s.get("a1").is_none());
    assert!(s.get("a2").is_some());

    let r = s
        .delete(DeletionRequest::ByScope { scope: "u1".into() })
        .unwrap();
    assert_eq!(r.deleted_count, 1); // a2 only
    assert!(s.get("a2").is_none());
    assert!(s.get("b1").is_some()); // other scope untouched
}

#[test]
fn returns_zero_for_missing_target() {
    let mut s = DataStore::new();
    s.put(rec("a1", "u1")).unwrap();
    let r = s
        .delete(DeletionRequest::ById {
            id: "missing".into(),
        })
        .unwrap();
    assert_eq!(r.deleted_count, 0);
    let r = s
        .delete(DeletionRequest::ByScope {
            scope: "none".into(),
        })
        .unwrap();
    assert_eq!(r.deleted_count, 0);
    assert!(s.get("a1").is_some());
}

#[test]
fn rejects_invalid_request_without_partial_delete() {
    let mut s = DataStore::new();
    s.put(rec("a1", "u1")).unwrap();
    assert_eq!(
        s.delete(DeletionRequest::ById { id: "".into() }),
        Err(DeletionError::InvalidRequest)
    );
    assert_eq!(
        s.delete(DeletionRequest::ByScope { scope: " ".into() }),
        Err(DeletionError::InvalidRequest)
    );
    assert!(s.get("a1").is_some());
}
