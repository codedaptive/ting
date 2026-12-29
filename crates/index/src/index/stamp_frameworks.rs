use std::path::Path;

use super::marker_stamp::MarkerStamp;
use super::stat_markers::stat_markers;
use super::with_framework_view::with_framework_view;
use super::{stamp_indexed_frameworks, DetectionContext};
use ::shared::git::default_vcs;
use ::store::Store;

pub(crate) fn stamp_frameworks(
    store: &Store,
    root: &Path,
    commit_tree: bool,
    scanned: &[String],
    frameworks: &[String],
    markers: &[(String, MarkerStamp)],
    write: &mut dyn FnMut(&str, &str),
) {
    let Ok(stored) = store.file_paths() else { return };
    let probed: Vec<String> = markers.iter().map(|(path, _)| path.clone()).collect();
    let detected = with_framework_view(&default_vcs(), root, commit_tree, &stored, |view| {
        let unchanged = stored == scanned && stat_markers(view, &probed) == markers;
        (!unchanged).then(|| DetectionContext::new(view.folder, &stored, view.files).framework_names())
    })
    .ok()
    .flatten();
    stamp_indexed_frameworks(frameworks, detected.as_deref().unwrap_or(frameworks), write);
}
