use std::borrow::Cow;
use std::path::Path;

use super::marker_stamp::MarkerStamp;
use super::stat_markers::stat_markers;
use super::with_framework_view::with_framework_view;
use super::{stamp_indexed_frameworks, DetectionContext};
use crate::RESOLVER_FRAMEWORKS_AT_INDEX_KEY;
use ::shared::git::Vcs;
use ::store::Store;

#[allow(clippy::too_many_arguments)]
pub(crate) fn stamp_frameworks<V: Vcs + Sync>(
    vcs: &V,
    store: &Store,
    root: &Path,
    commit_tree: bool,
    scanned: &[String],
    frameworks: &[String],
    markers: &[(String, MarkerStamp)],
    recorded: bool,
    write: &mut dyn FnMut(&str, &str),
) {
    if recorded {
        return;
    }
    let Ok(stored) = store.file_paths() else { return };
    let probed: Vec<String> = markers.iter().map(|(path, _)| path.clone()).collect();
    let detected = with_framework_view(vcs, root, commit_tree, &stored, |view| {
        if stored == scanned && stat_markers(view, &probed) == markers {
            return Some(Cow::Borrowed(frameworks));
        }
        let (names, unread) = DetectionContext::new(view.folder, &stored, view.files).framework_names();
        (!unread).then_some(Cow::Owned(names))
    });
    stamp_result(frameworks, detected.ok().flatten().as_deref(), write);
}

pub(super) fn stamp_result(
    frameworks: &[String],
    resolver: Option<&[String]>,
    write: &mut dyn FnMut(&str, &str),
) {
    stamp_indexed_frameworks(frameworks, resolver.unwrap_or_default(), &mut |key, value| {
        if resolver.is_some() || key != RESOLVER_FRAMEWORKS_AT_INDEX_KEY {
            write(key, value);
        }
    });
}
