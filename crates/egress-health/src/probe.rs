use std::future::Future;
use std::pin::Pin;

pub type ProbeFuture<'a> = Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>>;

pub trait EgressHealthProbe: Send + Sync {
    fn probe(&self, egress_id: &str) -> ProbeFuture<'_>;
}
