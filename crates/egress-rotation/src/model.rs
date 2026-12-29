#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RotationPool {
    pub candidates: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RotationDecision {
    pub selected_id: String,
    pub index: usize,
}
