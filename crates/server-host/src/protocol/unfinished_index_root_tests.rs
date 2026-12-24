// codechi:test zit
use super::cli_root::CliRoot;
use super::unfinished_index_root::unfinished_index_root;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use ::server_core::protocol::QueuePlace;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

type EnsureCall = (PathBuf, PathBuf, Option<String>);

struct Fake {
    place: Option<QueuePlace>,
    outcome: ProjectEnsureOutcome,
    reads: Mutex<Vec<(PathBuf, bool)>>,
    ensures: Mutex<Vec<EnsureCall>>,
}

impl ProjectBuilder for Fake {
    fn queue_place_in(&self, root: &Path, _: Option<&str>, ask: bool) -> Option<QueuePlace> {
        self.reads.lock().unwrap().push((root.into(), ask));
        self.place.clone()
    }
    fn ensure_in(&self, project_path: &Path, anchor_root: &Path, folder: Option<&str>) -> ProjectEnsureOutcome {
        self.ensures.lock().unwrap().push((project_path.into(), anchor_root.into(), folder.map(str::to_owned)));
        self.outcome.clone()
    }
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome { panic!("unexpected ensure") }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

enum Want { Building, Over(usize), Ready }

#[test]
fn zit_unfinished_index_root_reads_the_queue_then_ensures() {
    use QueuePlace::*;
    let root = PathBuf::from("/work/repo");
    let building = ProjectEnsureOutcome::Building { root: root.clone() };
    let ready = ProjectEnsureOutcome::Ready { root: root.clone() };
    let over = ProjectEnsureOutcome::OverCeiling { root: root.clone(), levels: 9 };
    let refused = ProjectEnsureOutcome::None { worktree: None, unbuilt: None };
    let rows = [
        ("queued", Some(Queued { jobs_ahead: 1, cold_builds_ahead: 0 }), Some(".named"), building.clone(), Want::Building, false),
        ("running", Some(Running), None, building.clone(), Want::Building, false),
        ("not queued, ensure builds", Some(NotQueued), Some(".named"), building, Want::Building, true),
        ("no queue answer, ensure ready", None, None, ready, Want::Building, true),
        ("not queued, over the ceiling", Some(NotQueued), Some(".named"), over, Want::Over(9), true),
        ("not queued, builder refuses", Some(NotQueued), None, refused, Want::Ready, true),
    ];
    for (case, place, key, outcome, want, ensured) in rows {
        let fake = Fake { place, outcome, reads: Mutex::default(), ensures: Mutex::default() };
        let picked = unfinished_index_root(&fake, root.clone(), key);
        let matched = match want {
            Want::Building => matches!(&picked, CliRoot::Building(got) if got == &root),
            Want::Over(levels) => matches!(&picked, CliRoot::OverCeiling(got, n) if got == &root && *n == levels),
            Want::Ready => matches!(&picked, CliRoot::Ready(got) if got == &root),
        };
        assert!(matched, "{case}");
        assert_eq!(*fake.reads.lock().unwrap(), vec![(root.clone(), true)], "{case}");
        let ensures = if ensured { vec![(root.clone(), root.clone(), key.map(str::to_owned))] } else { vec![] };
        assert_eq!(*fake.ensures.lock().unwrap(), ensures, "{case}");
    }
}
