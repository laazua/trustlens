#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeoNode {
    pub id: String,
    pub country_code: String,
    pub region: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeoRule {
    pub country_code: String,
    pub region: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeoSelection {
    pub matched_node_ids: Vec<String>,
}
