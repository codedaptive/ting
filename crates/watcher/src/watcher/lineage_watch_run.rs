use std::path::PathBuf;
use std::sync::mpsc;

use super::lineage_event_matches::lineage_event_matches;

pub(super) fn lineage_watch_run(
    inbox: mpsc::Receiver<notify::Result<notify::Event>>,
    targets: Vec<PathBuf>,
    mut on_change: impl FnMut(),
) {
    for event in &inbox {
        let changed = match event {
            Ok(event) => event.paths.iter().any(|path| lineage_event_matches(&targets, path)),
            Err(_) => true,
        };
        if changed {
            while inbox.try_recv().is_ok() {}
            on_change();
        }
    }
}
