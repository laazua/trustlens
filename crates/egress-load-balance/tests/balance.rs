use egress_load_balance::{
    BalanceDecision, BalanceError, BalancePool, LoadBalancer, RoundRobinBalancer,
};

#[test]
fn round_robin_distributes_and_wraps() {
    let lb = RoundRobinBalancer::new();
    let pool = BalancePool {
        candidates: vec!["n1".into(), "n2".into(), "n3".into()],
    };
    let d1 = lb.select(&pool).unwrap();
    let d2 = lb.select(&pool).unwrap();
    let d3 = lb.select(&pool).unwrap();
    let d4 = lb.select(&pool).unwrap();
    assert_eq!(d1.selected_id, "n1");
    assert_eq!(d2.selected_id, "n2");
    assert_eq!(d3.selected_id, "n3");
    assert_eq!(d4.selected_id, "n1");
}

#[test]
fn single_candidate_is_stable() {
    let lb = RoundRobinBalancer::new();
    let pool = BalancePool {
        candidates: vec!["only".into()],
    };
    assert_eq!(lb.select(&pool).unwrap().selected_id, "only");
    assert_eq!(lb.select(&pool).unwrap().selected_id, "only");
}

#[test]
fn empty_pool_fails_closed() {
    let lb = RoundRobinBalancer::new();
    let pool = BalancePool { candidates: vec![] };
    let err = lb.select(&pool).unwrap_err();
    assert_eq!(err, BalanceError::EmptyPool);
}

struct Fixed;
impl LoadBalancer for Fixed {
    fn select(&self, pool: &BalancePool) -> Result<BalanceDecision, BalanceError> {
        let selected_id = pool
            .candidates
            .last()
            .cloned()
            .ok_or(BalanceError::EmptyPool)?;
        Ok(BalanceDecision {
            selected_id,
            index: pool.candidates.len() - 1,
        })
    }
}

#[test]
fn custom_balancer_can_replace_default() {
    let lb = Fixed;
    let pool = BalancePool {
        candidates: vec!["a".into(), "b".into()],
    };
    let d = lb.select(&pool).unwrap();
    assert_eq!(d.selected_id, "b");
}
