//! Detect frameworks and remember the filesystem paths consulted.

mod detect_framework_names_stamped;
mod detection_context;
mod detection_context_framework_names;
mod detection_context_new;
mod detection_context_probed;
mod detection_context_resolution_context;
mod frameworks_named;
mod stat_markers;

pub use detect_framework_names_stamped::detect_framework_names_stamped;
pub use detection_context::DetectionContext;
pub use frameworks_named::frameworks_named;
pub use stat_markers::stat_markers;
