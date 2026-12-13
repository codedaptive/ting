//! Keep events observable after disposal; wait at most 20 s for an owner tearing down or collecting, then panic on expiry.
use std::path::Path;
use std::sync::{Arc, Mutex};

use super::{guard_registry_ready, GuardEvent};

pub fn guard_audit(root: &Path) -> Arc<Mutex<Vec<GuardEvent>>> {
    let audit = Arc::new(Mutex::new(Vec::new()));
    let mut fixtures = match guard_registry_ready(root) {
        Ok(fixtures) => fixtures,
        Err(diagnostic) => panic!("{diagnostic}"),
    };
    fixtures.entry(root.to_path_buf()).or_default().audit = Some(audit.clone());
    audit
}
