use crate::model::DnsRecordType;
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DnsCacheKey {
    pub domain: String,
    pub record_type: DnsRecordType,
}

impl DnsCacheKey {
    pub fn new(domain: &str, record_type: DnsRecordType) -> Option<Self> {
        let domain = domain.trim().trim_end_matches('.').to_ascii_lowercase();
        if domain.is_empty() {
            return None;
        }
        Some(Self {
            domain,
            record_type,
        })
    }
}

#[derive(Debug, Clone)]
pub struct DnsCacheEntry {
    pub addresses: Vec<IpAddr>,
    pub expires_at: Instant,
}

pub trait DnsCache: Send + Sync {
    fn get(&self, key: &DnsCacheKey) -> Option<Vec<IpAddr>>;
    fn put(&self, key: DnsCacheKey, addresses: Vec<IpAddr>);
}

#[derive(Debug)]
pub struct InMemoryDnsCache {
    ttl: Duration,
    map: Mutex<HashMap<DnsCacheKey, DnsCacheEntry>>,
}

impl InMemoryDnsCache {
    pub fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            map: Mutex::new(HashMap::new()),
        }
    }
}

impl DnsCache for InMemoryDnsCache {
    fn get(&self, key: &DnsCacheKey) -> Option<Vec<IpAddr>> {
        let mut map = self.map.lock().ok()?;
        match map.get(key) {
            Some(entry) if entry.expires_at > Instant::now() => Some(entry.addresses.clone()),
            Some(_) => {
                map.remove(key);
                None
            }
            None => None,
        }
    }

    fn put(&self, key: DnsCacheKey, addresses: Vec<IpAddr>) {
        if addresses.is_empty() {
            return;
        }
        if let Ok(mut map) = self.map.lock() {
            map.insert(
                key,
                DnsCacheEntry {
                    addresses,
                    expires_at: Instant::now() + self.ttl,
                },
            );
        }
    }
}
