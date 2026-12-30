use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuditOutcome {
    Allowed,
    Denied,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EgressAuditRecord {
    pub ts_ms: u64,
    pub domain: String,
    pub outcome: AuditOutcome,
    pub reason: String,
    pub egress_id: Option<String>,
}

impl EgressAuditRecord {
    pub fn new(
        domain: impl Into<String>,
        outcome: AuditOutcome,
        reason: impl Into<String>,
        egress_id: Option<String>,
    ) -> Self {
        let ts_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        Self {
            ts_ms,
            domain: domain.into(),
            outcome,
            reason: reason.into(),
            egress_id,
        }
    }
}

pub trait AuditSink: Send + Sync {
    fn record(&self, record: EgressAuditRecord);
}

#[derive(Debug, Default)]
pub struct NoopAuditSink;
impl AuditSink for NoopAuditSink {
    fn record(&self, _record: EgressAuditRecord) {}
}

#[derive(Debug)]
pub struct InMemoryAuditStore {
    capacity: usize,
    inner: Mutex<VecDeque<EgressAuditRecord>>,
}

impl InMemoryAuditStore {
    pub fn new(capacity: usize) -> Arc<Self> {
        Arc::new(Self {
            capacity: capacity.max(1),
            inner: Mutex::new(VecDeque::new()),
        })
    }

    pub fn snapshot(&self) -> Vec<EgressAuditRecord> {
        self.inner.lock().unwrap().iter().cloned().collect()
    }
}

impl AuditSink for InMemoryAuditStore {
    fn record(&self, record: EgressAuditRecord) {
        let mut g = self.inner.lock().unwrap();
        if g.len() >= self.capacity {
            g.pop_front();
        }
        g.push_back(record);
    }
}
