use data_collection_transparency::{CatalogError, DataCollectionCatalog, DataCollectionItem};

fn item(id: &str, data_type: &str, purpose: &str, note: Option<&str>) -> DataCollectionItem {
    DataCollectionItem {
        id: id.into(),
        data_type: data_type.into(),
        purpose: purpose.into(),
        note: note.map(Into::into),
    }
}

#[test]
fn lists_items_and_empty_state() {
    let mut c = DataCollectionCatalog::new();
    assert!(c.list().is_empty());

    c.add(item("ip", "IP 地址", "安全审计", Some("仅用于异常检测")))
        .unwrap();
    c.add(item("device", "设备标识", "设备管理", None)).unwrap();

    let list = c.list();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].id, "ip");
    assert_eq!(list[0].data_type, "IP 地址");
    assert_eq!(list[0].purpose, "安全审计");
    assert_eq!(list[0].note.as_deref(), Some("仅用于异常检测"));
    assert_eq!(list[1].note, None);
}

#[test]
fn add_update_remove_items() {
    let mut c = DataCollectionCatalog::new();
    c.add(item("ip", "IP 地址", "安全审计", None)).unwrap();
    c.update(item("ip", "IP 地址", "风控与审计", Some("最小化保留")))
        .unwrap();
    let list = c.list();
    assert_eq!(list[0].purpose, "风控与审计");
    assert_eq!(list[0].note.as_deref(), Some("最小化保留"));

    c.remove("ip").unwrap();
    assert!(c.list().is_empty());
    let err = c.remove("missing").unwrap_err();
    assert_eq!(err, CatalogError::NotFound);
    assert!(c.list().is_empty());
}

#[test]
fn rejects_invalid_or_duplicate_items() {
    let mut c = DataCollectionCatalog::new();
    assert_eq!(
        c.add(item("", "IP", "用途", None)).unwrap_err(),
        CatalogError::InvalidItem
    );
    assert_eq!(
        c.add(item("ip", " ", "用途", None)).unwrap_err(),
        CatalogError::InvalidItem
    );
    assert_eq!(
        c.add(item("ip", "IP", "", None)).unwrap_err(),
        CatalogError::InvalidItem
    );
    assert_eq!(
        c.add(item("ip", "IP", "用途", Some("   "))).unwrap_err(),
        CatalogError::InvalidItem
    );

    c.add(item("ip", "IP", "用途", None)).unwrap();
    assert_eq!(
        c.add(item("ip", "IP", "其他用途", None)).unwrap_err(),
        CatalogError::DuplicateId
    );
    assert_eq!(
        c.update(item("missing", "IP", "用途", None)).unwrap_err(),
        CatalogError::NotFound
    );
    // existing item unchanged
    assert_eq!(c.list().len(), 1);
    assert_eq!(c.list()[0].purpose, "用途");
}
