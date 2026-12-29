#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BalancePool {
    pub candidates: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BalanceDecision {
    pub selected_id: String,
    pub index: usize,
}
