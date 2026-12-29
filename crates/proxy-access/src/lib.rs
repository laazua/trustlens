pub mod model;
pub mod reqwest_client;
pub mod validate;

pub use model::{AccessError, AccessRequest, AccessResult, ProxyEndpoint, TargetResource};
pub use reqwest_client::ReqwestProxyClient;
pub use validate::validate_request;

pub trait ProxyAccess {
    fn fetch(&self, request: &AccessRequest) -> Result<AccessResult, AccessError>;
}
