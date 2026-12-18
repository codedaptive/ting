use super::{HttpListener, HttpShared};
use std::sync::Arc;

impl HttpListener {
    pub fn shared(&self) -> Arc<HttpShared> {
        self.shared.clone()
    }
}
