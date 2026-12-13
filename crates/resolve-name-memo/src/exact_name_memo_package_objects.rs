//! `ExactNameMemo::package_objects`.

use std::collections::HashMap;
use std::sync::{Arc, PoisonError};

use crate::exact_name_memo::ExactNameMemo;

impl ExactNameMemo {
    /// The project's Scala package objects: `scan`'s answer, run once for the memo's life (`scala_package_objects`).
    pub fn package_objects(
        &self,
        scan: impl FnOnce() -> HashMap<String, Vec<String>>,
    ) -> Arc<HashMap<String, Vec<String>>> {
        if let Some(known) = self.package_objects.lock().unwrap_or_else(PoisonError::into_inner).clone() {
            return known;
        }
        let scanned = Arc::new(scan());
        *self.package_objects.lock().unwrap_or_else(PoisonError::into_inner) = Some(scanned.clone());
        scanned
    }
}
