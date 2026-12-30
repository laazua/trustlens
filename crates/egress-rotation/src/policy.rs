use std::sync::atomic::{AtomicUsize, Ordering};

use crate::model::{RotationDecision, RotationPool};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RotationError {
    EmptyPool,
}

impl std::fmt::Display for RotationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyPool => write!(f, "no available egress candidate"),
        }
    }
}

impl std::error::Error for RotationError {}

pub trait RotationPolicy: Send + Sync {
    fn select(&self, pool: &RotationPool) -> Result<RotationDecision, RotationError>;
}

#[derive(Debug, Default)]
pub struct RoundRobinRotation {
    cursor: AtomicUsize,
}

impl RoundRobinRotation {
    pub fn new() -> Self {
        Self {
            cursor: AtomicUsize::new(0),
        }
    }
}

impl RotationPolicy for RoundRobinRotation {
    fn select(&self, pool: &RotationPool) -> Result<RotationDecision, RotationError> {
        if pool.candidates.is_empty() {
            return Err(RotationError::EmptyPool);
        }
        let i = self.cursor.fetch_add(1, Ordering::Relaxed);
        let index = i % pool.candidates.len();
        let selected_id = pool.candidates[index].clone();
        Ok(RotationDecision { selected_id, index })
    }
}
