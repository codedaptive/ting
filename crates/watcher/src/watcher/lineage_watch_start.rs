use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::mpsc;

use notify::{RecursiveMode, Watcher};

use super::lineage_event_matches::lineage_event_matches;
use super::{real_path, LineageWatch, WatchStartError};

impl LineageWatch {
    pub fn start(
        paths: &[PathBuf],
        on_change: impl FnMut() + Send + 'static,
    ) -> Result<LineageWatch, WatchStartError> {
        let mut folders = BTreeMap::new();
        let mut targets = Vec::new();
        for path in paths {
            if path.is_dir() {
                let folder = real_path(path).map_err(failed)?;
                targets.push(folder.clone());
                folders.insert(folder, RecursiveMode::Recursive);
            } else if let (Some(parent), Some(name)) = (path.parent(), path.file_name()) {
                if !parent.is_dir() {
                    continue;
                }
                let folder = real_path(parent).map_err(failed)?;
                targets.push(folder.join(name));
                folders.entry(folder).or_insert(RecursiveMode::NonRecursive);
            }
        }
        if folders.is_empty() {
            return Ok(Self { _watcher: None });
        }
        let (events, inbox) = mpsc::channel();
        let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            if let Ok(event) = event {
                let _ = events.send(event);
            }
        })
        .map_err(failed)?;
        for (folder, mode) in folders {
            watcher.watch(&folder, mode).map_err(failed)?;
        }
        std::thread::Builder::new()
            .name("tessera-lineage-watch".into())
            .spawn(move || run(inbox, targets, on_change))
            .map_err(failed)?;
        Ok(Self { _watcher: Some(watcher) })
    }
}

fn failed(error: impl std::fmt::Display) -> WatchStartError {
    WatchStartError::Failed(error.to_string())
}

fn run(inbox: mpsc::Receiver<notify::Event>, targets: Vec<PathBuf>, mut on_change: impl FnMut()) {
    for event in &inbox {
        if event.paths.iter().any(|path| lineage_event_matches(&targets, path)) {
            while inbox.try_recv().is_ok() {}
            on_change();
        }
    }
}
