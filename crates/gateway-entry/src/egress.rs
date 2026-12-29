use crate::model::{ForwardingError, TargetAddr};
use tokio::io::{AsyncRead, AsyncWrite};

pub trait Tunnel: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> Tunnel for T {}

pub type BoxedTunnel = Box<dyn Tunnel>;

pub trait EgressConnector: Send + Sync {
    fn connect(
        &self,
        target: &TargetAddr,
    ) -> impl std::future::Future<Output = Result<BoxedTunnel, ForwardingError>> + Send;
}
