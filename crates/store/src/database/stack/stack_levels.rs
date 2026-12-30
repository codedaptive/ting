use std::sync::Arc;

use crate::database::{LayeredStore, Store};

pub(in crate::database) struct StackLevels {
    pub(in crate::database) bottom: Arc<Store>,
    pub(in crate::database) above: Vec<Arc<LayeredStore>>,
}
