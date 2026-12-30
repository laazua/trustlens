use egress_rotation::{
    RotationDecision, RotationError, RotationPolicy, RotationPool, RoundRobinRotation,
};

#[test]
fn round_robin_rotates_and_wraps() {
    let policy = RoundRobinRotation::new();
    let pool = RotationPool {
        candidates: vec![
            "egress-a".to_string(),
            "egress-b".to_string(),
            "egress-c".to_string(),
        ],
    };

    let d1 = policy.select(&pool).unwrap();
    let d2 = policy.select(&pool).unwrap();
    let d3 = policy.select(&pool).unwrap();
    let d4 = policy.select(&pool).unwrap();

    assert_eq!(d1.selected_id, "egress-a");
    assert_eq!(d2.selected_id, "egress-b");
    assert_eq!(d3.selected_id, "egress-c");
    assert_eq!(d4.selected_id, "egress-a");
    assert_eq!(d1.index, 0);
    assert_eq!(d4.index, 0);
}

#[test]
fn single_candidate_is_stable() {
    let policy = RoundRobinRotation::new();
    let pool = RotationPool {
        candidates: vec!["only".to_string()],
    };
    let d1 = policy.select(&pool).unwrap();
    let d2 = policy.select(&pool).unwrap();
    assert_eq!(d1.selected_id, "only");
    assert_eq!(d2.selected_id, "only");
}

#[test]
fn empty_pool_fails_closed() {
    let policy = RoundRobinRotation::new();
    let pool = RotationPool { candidates: vec![] };
    let err = policy.select(&pool).unwrap_err();
    assert_eq!(err, RotationError::EmptyPool);
    assert_eq!(err.to_string(), "no available egress candidate");
}

struct FixedPolicy;
impl RotationPolicy for FixedPolicy {
    fn select(&self, pool: &RotationPool) -> Result<RotationDecision, RotationError> {
        let selected_id = pool
            .candidates
            .last()
            .cloned()
            .ok_or(RotationError::EmptyPool)?;
        Ok(RotationDecision {
            selected_id,
            index: pool.candidates.len() - 1,
        })
    }
}

#[test]
fn custom_policy_can_replace_default() {
    let policy = FixedPolicy;
    let pool = RotationPool {
        candidates: vec!["a".to_string(), "b".to_string()],
    };
    let d = policy.select(&pool).unwrap();
    assert_eq!(d.selected_id, "b");
    assert_eq!(d.index, 1);
}
