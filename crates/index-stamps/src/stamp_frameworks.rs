//! `stamp_frameworks`: a successful cold build's framework stamp.

use std::path::Path;
use std::time::SystemTime;

use index_frameworks::stat_markers;
use crate::stamp_indexed_frameworks::stamp_indexed_frameworks;
use index_frameworks::DetectionContext;
use graph_api::ProjectGraph;

/// A successful run's framework stamp (fork `src/index.ts`:901): `frameworks`, the detection made after the scan,
/// extracted every file, and the resolver set is what detection finds over the files the store now holds, the set
/// `read_index_status_facts` compares it with. The fork detects again after the store is populated (`src/index.ts`:771,
/// 1050), so a framework marker edited after the post-scan detection gives the post-edit set unless its size and modification time both stay the same, which a stat cannot see.
///
/// `frameworks` is reused as the resolver set only when the store's files are exactly the `scanned` paths (a full cold
/// index) and every path that detection probed has the modification time and size (or absence) it had in `markers`
/// (`stat_markers`); a second whole-repo detection costs about 2.75 s on the parity corpus, mostly Vapor's file reads,
/// where a stat reads metadata only, no file contents. Otherwise detection runs again over the store's files. `markers` is taken
/// right after the post-scan detection, so an edit made while that detection was still reading can be missed; so can
/// an edit that keeps both the size and the modification time.
/// Advisory like the fork's: a failed read of the store's files skips the stamp. The stamp's pairs go to `write`
/// (`stamp_indexed_frameworks`); the cold build collects them into its finishing write (`finish_index_build`).
pub(crate) fn stamp_frameworks(
    store: &dyn ProjectGraph,
    root: &Path,
    scanned: &[String],
    frameworks: &[String],
    markers: &[(String, Option<(SystemTime, u64)>)],
    write: &mut dyn FnMut(&str, &str),
) {
    let Ok(files) = store.all_files() else { return };
    let mut stored: Vec<String> = files.into_iter().map(|file| file.path).collect();
    stored.sort();
    let probed: Vec<String> = markers.iter().map(|(path, _)| path.clone()).collect();
    let unchanged = stored == scanned && stat_markers(root, &probed) == markers;
    let detected = (!unchanged).then(|| DetectionContext::new(root, &stored).framework_names());
    stamp_indexed_frameworks(frameworks, detected.as_deref().unwrap_or(frameworks), write);
}
