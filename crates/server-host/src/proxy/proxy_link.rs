use std::ops::Deref;
use std::sync::Arc;

#[derive(Clone)]
pub struct ProxyLink(pub(super) Arc<ccsrv_relay::ProxyLink>);

impl Deref for ProxyLink {
    type Target = Arc<ccsrv_relay::ProxyLink>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
