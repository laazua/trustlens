use std::sync::Arc;

use crate::model::CandidateSelector;

pub struct RotationCandidateSelector {
    policy: Arc<dyn egress_rotation::RotationPolicy>,
}

impl RotationCandidateSelector {
    pub fn new(policy: Arc<dyn egress_rotation::RotationPolicy>) -> Self {
        Self { policy }
    }
}

impl CandidateSelector for RotationCandidateSelector {
    fn select(&self, _primary: &str, candidates: &[String]) -> Vec<String> {
        if candidates.is_empty() {
            return Vec::new();
        }
        let pool = egress_rotation::RotationPool {
            candidates: candidates.to_vec(),
        };
        let Ok(decision) = self.policy.select(&pool) else {
            return Vec::new();
        };
        reorder_with_selected(candidates, &decision.selected_id)
    }
}

pub struct LoadBalanceCandidateSelector {
    balancer: Arc<dyn egress_load_balance::LoadBalancer>,
}

impl LoadBalanceCandidateSelector {
    pub fn new(balancer: Arc<dyn egress_load_balance::LoadBalancer>) -> Self {
        Self { balancer }
    }
}

impl CandidateSelector for LoadBalanceCandidateSelector {
    fn select(&self, _primary: &str, candidates: &[String]) -> Vec<String> {
        if candidates.is_empty() {
            return Vec::new();
        }
        let pool = egress_load_balance::BalancePool {
            candidates: candidates.to_vec(),
        };
        let Ok(decision) = self.balancer.select(&pool) else {
            return Vec::new();
        };
        reorder_with_selected(candidates, &decision.selected_id)
    }
}

fn reorder_with_selected(candidates: &[String], selected: &str) -> Vec<String> {
    let mut out = Vec::with_capacity(candidates.len());
    if candidates.iter().any(|c| c == selected) {
        out.push(selected.to_string());
    } else {
        // unknown selection -> fail closed
        return Vec::new();
    }
    for c in candidates {
        if c != selected {
            out.push(c.clone());
        }
    }
    out
}
