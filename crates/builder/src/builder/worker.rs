use std::process::Child;
use std::sync::{Arc, Mutex};

use super::service_shared::ServiceShared;

pub(super) struct Worker<'a> {
    pub(super) child: Arc<Mutex<Child>>,
    pub(super) shared: &'a ServiceShared,
    pub(super) id: &'a str,
    pub(super) completed: bool,
}
