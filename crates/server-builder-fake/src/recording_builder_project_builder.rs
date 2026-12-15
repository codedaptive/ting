//! Keep held roots and count only jobs accepted before shutdown.

use crate::RecordingBuilder;
use builder_protocol::{BuilderFreshness, EnsureOutcome, InitAnswer, MaintenanceReport, SeedOutcome};
use index_data::{IndexProgress, IndexResult, ProjectKind, SyncResult};
use server_builder_api::{ProjectBuilder, NO_INDEX};
use std::path::Path;
use std::sync::atomic::Ordering;

impl<E, P> ProjectBuilder<E, P> for RecordingBuilder<E, P>
where E: Clone + Send + Sync, P: Clone + Send + Sync {
    fn ensure(&self, root: &Path, anchor: &Path) -> EnsureOutcome {
        self.ensure_in(root, anchor, None)
    }

    fn ensure_in(&self, root: &Path, anchor: &Path, folder: Option<&str>) -> EnsureOutcome {
        if self.stopped.load(Ordering::Acquire) { return NO_INDEX; }
        let suffix = folder.map(|key| format!(" in {key}")).unwrap_or_default();
        self.asked.lock().unwrap().push(format!("ensure {} {}{suffix}", root.display(), anchor.display()));
        let first = {
            let mut calls = self.holds.lock().unwrap();
            calls.push((root.into(), anchor.into(), folder.map(str::to_owned)));
            calls.len() == 1
        };
        if let Some(wait) = &self.before_ensure { wait(); }
        if folder.is_some() || (first && self.first_none) { return NO_INDEX; }
        if self.take_holds {
            self.held.lock().unwrap().insert(root.into());
            return EnsureOutcome::Ready { root: root.to_string_lossy().into_owned() };
        }
        self.outcome.lock().unwrap().clone().unwrap_or(NO_INDEX)
    }

    fn freshness(&self, root: &Path) -> Option<BuilderFreshness> {
        if self.stopped.load(Ordering::Acquire) { return None; }
        if self.held.lock().unwrap().contains(root) {
            return Some(BuilderFreshness {
                root: root.to_string_lossy().into_owned(), watching: true,
                degraded_reason: None, recovering: false, pending_files: vec![],
            });
        }
        self.fresh.lock().unwrap().as_ref().filter(|f| Path::new(&f.root) == root).cloned()
    }

    fn release(&self, root: &Path) {
        if self.stopped.load(Ordering::Acquire) { return; }
        self.held.lock().unwrap().remove(root);
        self.asked.lock().unwrap().push(format!("release {}", root.display()));
        if let Some(released) = &self.on_release { released(root); }
    }

    fn release_in(&self, root: &Path, folder: Option<&str>) {
        if self.request("release_in", root, folder).is_some() && folder.is_none() {
            self.release(root);
        }
    }

    fn stop(&self) {
        if !self.stopped.swap(true, Ordering::AcqRel) {
            self.held.lock().unwrap().clear();
            self.asked.lock().unwrap().push("stop".into());
        }
    }

    fn run_maintenance(&self) -> Option<Result<MaintenanceReport, E>> {
        if self.stopped.load(Ordering::Acquire) { return None; }
        self.calls.fetch_add(1, Ordering::SeqCst);
        if let Some(wait) = &self.before_maintenance { wait(); }
        self.maintenance.clone()
    }

    fn sync(&self, root: &Path) -> Option<Result<Option<SyncResult>, E>> {
        self.sync_in(root, None)
    }

    fn sync_in(&self, root: &Path, folder: Option<&str>) -> Option<Result<Option<SyncResult>, E>> {
        self.request("sync_in", root, folder)?;
        if let Some(wait) = &self.before_sync { wait(); }
        if !self.held.lock().unwrap().contains(root) {
            if let Some(error) = &self.not_held { return Some(Err(error.clone())); }
        }
        self.answer.clone()
    }

    fn seed_in(&self, root: &Path, folder: Option<&str>) -> Option<SeedOutcome> {
        self.request("seed_in", root, folder)?;
        None
    }

    fn sync_paths(&self, root: &Path, paths: &[String]) -> Option<Result<P, E>> {
        self.sync_paths_in(root, paths, None)
    }

    fn sync_paths_in(&self, root: &Path, paths: &[String], folder: Option<&str>) -> Option<Result<P, E>> {
        self.request("sync_paths_in", root, folder)?;
        self.path_requests.lock().unwrap().push((root.into(), paths.to_vec()));
        self.paths.clone()
    }

    fn register(&self, root: &Path, base: &str, kind: ProjectKind) -> Option<Result<serde_json::Value, E>> {
        if self.stopped.load(Ordering::Acquire) { return None; }
        self.registrations.lock().unwrap().push((root.into(), base.into(), kind));
        self.registration.clone()
    }

    fn init(&self, root: &Path, folder: Option<&str>) -> Option<Result<InitAnswer, E>> {
        self.write("init", root, folder, false, InitAnswer::AlreadyInitialized { root: root.to_string_lossy().into_owned() })
    }

    fn index(&self, root: &Path, folder: Option<&str>, quiet: bool) -> Option<Result<IndexResult, E>> {
        self.write("index", root, folder, quiet, self.build.clone()?)
    }

    fn remove_index(&self, root: &Path, folder: Option<&str>) -> Option<Result<bool, E>> {
        self.write("remove_index", root, folder, false, true)
    }

    fn index_with_progress(&self, root: &Path, folder: Option<&str>, quiet: bool,
        progress: &mut dyn FnMut(&IndexProgress)) -> Option<Result<IndexResult, E>> {
        let result = self.index(root, folder, quiet)?;
        self.progress.iter().for_each(progress);
        Some(result)
    }

    fn init_with_progress(&self, root: &Path, folder: Option<&str>,
        progress: &mut dyn FnMut(&IndexProgress)) -> Option<Result<InitAnswer, E>> {
        let result = self.init(root, folder)?;
        self.progress.iter().for_each(progress);
        Some(result)
    }
}

impl<E: Clone, P> RecordingBuilder<E, P> {
    fn request(&self, method: &'static str, root: &Path, folder: Option<&str>) -> Option<()> {
        if self.stopped.load(Ordering::Acquire) { return None; }
        self.asked_in.lock().unwrap().push((method, root.into(), folder.map(str::to_owned)));
        Some(())
    }

    fn write<T>(&self, method: &'static str, root: &Path, folder: Option<&str>, quiet: bool, ok: T)
        -> Option<Result<T, E>> {
        if self.stopped.load(Ordering::Acquire) { return None; }
        self.writes.lock().unwrap().push((method, root.into(), folder.map(str::to_owned), quiet));
        if let Some(probe) = &self.before_write { probe(root); }
        Some(self.write_error.clone().map_or(Ok(ok), Err))
    }
}
