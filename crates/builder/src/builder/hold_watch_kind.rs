use std::path::Path;
use std::sync::atomic::Ordering;

use super::service_shared::ServiceShared;
use super::WatchKind;
use ::repo_state::{read_folder_lineage, FolderLineage, Vcs};
use ::watcher::{watch_gate_of, WatchGate, WatchProbe};

pub(super) fn hold_watch_kind(
    shared: &ServiceShared,
    root: &Path,
    probe: &WatchProbe,
    vcs: &dyn Vcs,
) -> (WatchKind, Option<FolderLineage>) {
    let gate = watch_gate_of(probe).unwrap_or_else(|value| {
        if !shared.gate_named.swap(true, Ordering::Relaxed) {
            shared.log(&format!("CCTING_WATCH={value} is not auto, filesystem or vcs; watching as auto"));
        }
        WatchGate::Auto
    });
    let lineage = read_folder_lineage(vcs, root).ok();
    let kind = match (gate, &lineage) {
        (WatchGate::Auto | WatchGate::Vcs, Some(FolderLineage::Unborn | FolderLineage::Layers(_))) => WatchKind::Vcs,
        _ => WatchKind::Filesystem,
    };
    (kind, lineage)
}
