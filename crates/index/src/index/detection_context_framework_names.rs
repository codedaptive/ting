use std::sync::Arc;

use super::DetectionContext;
use ::resolve::frameworks::{FrameworkRegistry, FrameworkResolver};

impl DetectionContext<'_> {
    pub(crate) fn framework_names(&self) -> (Vec<String>, bool) {
        reported_names(FrameworkRegistry::default().detect_report(self))
    }
}

pub(super) fn reported_names(
    (detected, unread): (Vec<Arc<dyn FrameworkResolver>>, bool),
) -> (Vec<String>, bool) {
    (detected.iter().map(|resolver| resolver.name().to_string()).collect(), unread)
}
