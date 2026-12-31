use super::ProxyLink;
use crate::daemon::TING;
use crate::protocol::Session;
use std::io::Write;

impl ProxyLink {
    pub fn new(local: Session, out: Box<dyn Write + Send>) -> Self {
        Self(ccsrv_relay::ProxyLink::new(&TING, local, out))
    }
}
