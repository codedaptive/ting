//! `detect_framework_names_stamped`: framework detection over a list of files, with the state of the paths it probed.

use std::path::Path;
use std::time::SystemTime;

use crate::stat_markers::stat_markers;
use crate::detection_context::DetectionContext;

/// The names of the frameworks detected over `files` under `root` (`DetectionContext::framework_names`), with
/// `stat_markers` of every path the detection probed, taken right after it, so a later `stat_markers` of the same
/// paths can tell whether the answer may have changed.
pub fn detect_framework_names_stamped(
    root: &Path,
    files: &[String],
) -> (Vec<String>, Vec<(String, Option<(SystemTime, u64)>)>) {
    let context = DetectionContext::new(root, files);
    let names = context.framework_names();
    (names, stat_markers(root, &context.probed()))
}
