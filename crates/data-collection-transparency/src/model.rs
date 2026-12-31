use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataCollectionItem {
    pub id: String,
    pub data_type: String,
    pub purpose: String,
    pub note: Option<String>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataCollectionCatalog {
    pub items: Vec<DataCollectionItem>,
}
