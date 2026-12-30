use std::sync::atomic::{AtomicUsize, Ordering};

use crate::model::{BalanceDecision, BalancePool};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BalanceError {
    EmptyPool,
}

impl std::fmt::Display for BalanceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyPool => write!(f, "no available egress candidate"),
        }
    }
}

impl std::error::Error for BalanceError {}

pub trait LoadBalancer: Send + Sync {
    fn select(&self, pool: &BalancePool) -> Result<BalanceDecision, BalanceError>;
}

#[derive(Debug, Default)]
pub struct RoundRobinBalancer {
    cursor: AtomicUsize,
}

impl RoundRobinBalancer {
    pub fn new() -> Self {
        Self {
            cursor: AtomicUsize::new(0),
        }
    }
}

impl LoadBalancer for RoundRobinBalancer {
    fn select(&self, pool: &BalancePool) -> Result<BalanceDecision, BalanceError> {
        if pool.candidates.is_empty() {
            return Err(BalanceError::EmptyPool);
        }
        let i = self.cursor.fetch_add(1, Ordering::Relaxed);
        let index = i % pool.candidates.len();
        Ok(BalanceDecision {
            selected_id: pool.candidates[index].clone(),
            index,
        })
    }
}
