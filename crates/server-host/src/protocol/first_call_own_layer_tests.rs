// codechi:test zit
use super::cli_root::CliRoot;
use super::first_call_own_layer::first_call_own_layer;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use crate::engine::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::{QueuePlace, ToolRegistry};
use ::shared::test_repo::TempDir;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

type EnsureCall = (PathBuf, PathBuf, Option<String>);

struct Fake {
    outcome: ProjectEnsureOutcome,
    place: Option<QueuePlace>,
    ensures: Mutex<Vec<EnsureCall>>,
    reads: Mutex<Vec<(PathBuf, bool)>>,
}

impl ProjectBuilder for Fake {
    fn ensure_in(&self, project_path: &Path, anchor_root: &Path, folder: Option<&str>) -> ProjectEnsureOutcome {
        self.ensures.lock().unwrap().push((project_path.into(), anchor_root.into(), folder.map(str::to_owned)));
        self.outcome.clone()
    }
    fn queue_place_in(&self, root: &Path, _: Option<&str>, ask: bool) -> Option<QueuePlace> {
        self.reads.lock().unwrap().push((root.into(), ask));
        self.place.clone()
    }
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome { panic!("unexpected ensure") }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

enum Want { Building, Over(usize), Missing }
enum Calls { Nothing, Ensure, Read }
enum Index { Nowhere, AtStart, Foreign, OtherSqlite }
enum Vcs { Outside, StartIsRoot, StartIsBelowRoot }

struct Row {
    case: &'static str,
    builder: bool,
    vcs: Vcs,
    index: Index,
    ensure: bool,
    outcome: fn(&Path) -> ProjectEnsureOutcome,
    place: Option<QueuePlace>,
    want: Want,
    calls: Calls,
}

fn building(root: &Path) -> ProjectEnsureOutcome { ProjectEnsureOutcome::Building { root: root.into() } }
fn ready(root: &Path) -> ProjectEnsureOutcome { ProjectEnsureOutcome::Ready { root: root.into() } }
fn over(root: &Path) -> ProjectEnsureOutcome { ProjectEnsureOutcome::OverCeiling { root: root.into(), levels: 9 } }
fn refused(_: &Path) -> ProjectEnsureOutcome { ProjectEnsureOutcome::None { unbuilt: None } }

fn row(case: &'static str, want: Want, calls: Calls) -> Row {
    Row { case, builder: true, vcs: Vcs::StartIsRoot, index: Index::Nowhere, ensure: true, outcome: building, place: None, want, calls }
}

fn empty_index(root: &Path) {
    let path = ::store::location::database_path_in(root, None);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "").unwrap();
}

fn foreign_file(root: &Path) {
    let path = ::store::location::database_path_in(root, None);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, b"not a sqlite database".repeat(20)).unwrap();
}

fn sqlite_with_an_unrelated_table(root: &Path) {
    let runs: [(usize, &[u8]); 6] = [
        (0x0, b"\x53\x51\x4c\x69\x74\x65\x20\x66\x6f\x72\x6d\x61\x74\x20\x33\x00\x02\x00\x01\x01\x0c\x40\x20\x20\x00\x00\x00\x01\x00\x00\x00\x02"),
        (0x2b, b"\x01\x00\x00\x00\x04"),
        (0x3b, b"\x01"),
        (0x5f, b"\x01\x00\x2e\x99\xb0\x0d\x00\x00\x00\x01\x01\xbb\x00\x01\xbb"),
        (0x1bb, b"\x37\x01\x06\x17\x1f\x1f\x01\x3ftableunrelatedunrelated\x02CREATE TABLE unrelated(x)"),
        (0x200, b"\x0d\x00\x00\x00\x00\x01\xf4"),
    ];
    let mut bytes = vec![0u8; 1024];
    for (offset, run) in runs {
        bytes[offset..offset + run.len()].copy_from_slice(run);
    }
    let path = ::store::location::database_path_in(root, None);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

mod integration {
    use super::*;

    #[test]
    fn zit_first_call_own_layer_queues_on_a_call_and_asks_nothing_on_status() {
        use QueuePlace::*;
        let rows = [
            row("first call queues", Want::Building, Calls::Ensure),
            Row { outcome: ready, ..row("ensure ready is still a build", Want::Building, Calls::Ensure) },
            Row { outcome: over, ..row("ensure over the ceiling", Want::Over(9), Calls::Ensure) },
            Row { outcome: refused, ..row("builder refuses", Want::Missing, Calls::Ensure) },
            Row { vcs: Vcs::Outside, ..row("plain folder", Want::Missing, Calls::Read) },
            Row { index: Index::AtStart, ..row("0-byte index at start", Want::Building, Calls::Ensure) },
            Row { index: Index::Foreign, ..row("foreign file at start", Want::Missing, Calls::Read) },
            Row { index: Index::OtherSqlite, ..row("SQLite file with an unrelated table at start", Want::Building, Calls::Ensure) },
            Row { place: Some(Queued { jobs_ahead: 1, cold_builds_ahead: 0 }), ..row("queued at the checkout root", Want::Building, Calls::Read) },
            Row { vcs: Vcs::Outside, place: Some(Queued { jobs_ahead: 0, cold_builds_ahead: 0 }), ..row("flat folder with a queued build", Want::Building, Calls::Read) },
            Row { vcs: Vcs::Outside, index: Index::AtStart, place: Some(NotQueued), ..row("flat schema-less file with no job", Want::Missing, Calls::Read) },
            Row { vcs: Vcs::StartIsBelowRoot, ..row("subfolder of a checkout", Want::Missing, Calls::Nothing) },
            Row { ensure: false, place: Some(Running), ..row("status leaves the builder to its bounded reads", Want::Missing, Calls::Nothing) },
            Row { builder: false, ..row("no builder", Want::Missing, Calls::Nothing) },
        ];
        for row in rows {
            let case = row.case;
            let tmp = TempDir::new("first-call-own-layer");
            let repo = tmp.path.join("repo");
            let start = repo.join("src").join("app");
            std::fs::create_dir_all(&start).unwrap();
            match row.index {
                Index::Nowhere => {}
                Index::AtStart => empty_index(&start),
                Index::Foreign => foreign_file(&start),
                Index::OtherSqlite => sqlite_with_an_unrelated_table(&start),
            }
            let fake = Arc::new(Fake {
                outcome: (row.outcome)(&start),
                place: row.place,
                ensures: Mutex::default(),
                reads: Mutex::default(),
            });
            let answer = match row.vcs {
                Vcs::Outside => None,
                Vcs::StartIsRoot => Some(start.clone()),
                Vcs::StartIsBelowRoot => Some(repo.clone()),
            };
            let mut engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
                .with_vcs_root(Arc::new(move |_| answer.clone()));
            if row.builder {
                engine = engine.with_builder(fake.clone());
            }
            let picked = first_call_own_layer(&engine, &start, None, row.ensure);
            let matched = match row.want {
                Want::Building => matches!(&picked, CliRoot::Building(root) if root == &start),
                Want::Over(levels) => matches!(&picked, CliRoot::OverCeiling(root, got) if root == &start && *got == levels),
                Want::Missing => matches!(picked, CliRoot::Missing),
            };
            assert!(matched, "{case}");
            let (ensures, reads) = match row.calls {
                Calls::Nothing => (vec![], vec![]),
                Calls::Ensure => (vec![(start.clone(), start.clone(), None)], vec![(start.clone(), true)]),
                Calls::Read => (vec![], vec![(start.clone(), true)]),
            };
            assert_eq!(*fake.ensures.lock().unwrap(), ensures, "{case}");
            assert_eq!(*fake.reads.lock().unwrap(), reads, "{case}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn zit_first_call_own_layer_compares_the_canonical_start_with_the_checkout_root() {
        let tmp = TempDir::new("first-call-canonical-start");
        let repo = tmp.path.join("repo");
        let start = tmp.path.join("link");
        std::fs::create_dir(&repo).unwrap();
        std::os::unix::fs::symlink(&repo, &start).unwrap();
        let root = std::fs::canonicalize(&repo).unwrap();
        let fake = Arc::new(Fake {
            outcome: building(&start),
            place: None,
            ensures: Mutex::default(),
            reads: Mutex::default(),
        });
        let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
            .with_vcs_root(Arc::new(move |_| Some(root.clone())))
            .with_builder(fake.clone());
        assert!(matches!(first_call_own_layer(&engine, &start, None, true), CliRoot::Building(root) if root == start));
        assert_eq!(*fake.ensures.lock().unwrap(), vec![(start.clone(), start.clone(), None)]);
        assert_eq!(*fake.reads.lock().unwrap(), vec![(start, true)]);
    }
}
