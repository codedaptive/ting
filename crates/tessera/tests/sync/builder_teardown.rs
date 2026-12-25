// codechi:test rit
//! Worktree maintenance against real repositories, registry files and builder service.

use std::cell::RefCell;
use std::fs;
use std::sync::Arc;

use ::builder::registry::{
    judge_root, layer_path, pin_project, record_path, register_project, register_project_over,
    registered_project_of, sweep_worktrees, tear_down_gone_root, tear_down_root, GoneTeardown, ProjectKind,
    RegisterOptions, TeardownVerdict,
};
use ::builder::{MaintenanceReport, StepOutcome};
use ::host_lock::writer::{read_writer_lock, WRITER_LOCK_FILE};
use ::index::overlay::build_overlay;
use ::index::{index_repo, IndexOptions, NoSearchSink};
use ::repo_state::{GitVcs, Revision};
use ::store::location::{database_path, DEFAULT_INDEX_DIR};
use ::store::{LayeredStore, Store};
use serde_json::json;

use crate::builder_process_support::wait_until;
use crate::builder_service_support::{in_process, in_process_with};
use crate::builder_teardown_support::{guarded, Fixture};
use crate::support::git;

#[test]
fn zit_tear_down_gone_root() {
    let cases = [
        ("removed", true, false, false, false, Some(GoneTeardown::Removed), false, false, true),
        ("layer_removed", true, true, false, false, Some(GoneTeardown::LayerRemoved), false, false, true),
        ("present", true, false, true, false, Some(GoneTeardown::Present), true, true, false),
        #[cfg(unix)]
        ("dangling", true, false, false, false, Some(GoneTeardown::Present), true, true, false),
        ("nothing_registered", false, false, false, false, Some(GoneTeardown::NothingRegistered), false, false, true),
        ("release_failed", true, false, false, true, None, true, true, true),
    ];
    let mut failures = Vec::new();
    for (name, registered, remove_record, present, fail_release, expected, record_kept, layer_kept, releases) in cases {
        let result = std::panic::catch_unwind(|| guarded(move || {
            let f = Fixture::new(name);
            let root = fs::canonicalize(&f.root).unwrap().to_string_lossy().into_owned();
            let record = record_path(&f.state, &root);
            let layer = layer_path(&f.state, &root);
            if registered {
                register_project_over(&f.state, &f.root, &RegisterOptions {
                    base: Some(f.main.to_string_lossy().into_owned()),
                    kind: Some(ProjectKind::Overlay),
                    ..Default::default()
                }, &GitVcs::default()).unwrap();
                assert!(record.is_file() && layer.is_file(), "{name}");
            }
            if remove_record {
                fs::remove_file(&record).unwrap();
            }
            if !present {
                fs::remove_dir_all(&f.root).unwrap();
            }
            #[cfg(unix)]
            if name == "dangling" {
                let target = f.tree.root.join("removed-target");
                fs::create_dir(&target).unwrap();
                std::os::unix::fs::symlink(&target, &f.root).unwrap();
                fs::remove_dir(&target).unwrap();
            }
            let called = RefCell::new(Vec::new());
            let actual = tear_down_gone_root(&f.state, &f.root, &|path| {
                called.borrow_mut().push(path.to_owned());
                if fail_release { Err("release failed".to_owned()) } else { Ok(()) }
            });
            if let Some(expected) = expected {
                assert_eq!(actual, Ok(expected), "{name}");
            } else {
                assert_eq!(actual, Err(format!("could not release {root}: release failed")), "{name}");
            }
            assert_eq!(record.is_file(), record_kept, "{name}");
            assert_eq!(layer.is_file(), layer_kept, "{name}");
            assert_eq!(*called.borrow(), if releases { vec![root] } else { vec![] }, "{name}");
        }));
        if result.is_err() {
            failures.push(name);
        }
        eprintln!("{name}: {}", if result.is_ok() { "ok" } else { "FAILED" });
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}

#[test]
fn zit_absent_folder_maintenance_removes_record_and_layer() {
    guarded(|| {
        let f = Fixture::new("teardown-absent");
        let rec = register_project_over(&f.state, &f.root, &RegisterOptions {
            base: Some(f.main.to_string_lossy().into_owned()),
            kind: Some(ProjectKind::Overlay),
            ..Default::default()
        }, &GitVcs::default()).unwrap();
        let record = record_path(&f.state, &rec.root);
        let layer = layer_path(&f.state, &rec.root);
        assert!(record.is_file() && layer.is_file());
        fs::remove_dir_all(&f.root).unwrap();
        let (mut wire, _, serving) = in_process(&f.state);
        let reply = wire.request("runMaintenance", json!({}));
        assert_eq!(reply["ok"], true, "{reply}");
        let report: MaintenanceReport = serde_json::from_value(reply["result"].clone()).unwrap();
        assert!(report.steps.iter().any(|step| step.step == "maintain-remove-gone" && matches!(step.outcome, StepOutcome::Done(_))));
        assert!(!record.exists());
        assert!(!layer.exists());
        wire.close();
        serving.join().unwrap();
    });
}

#[test]
fn zit_gone_held_overlay_without_record_removes_layer() {
    guarded(|| {
        let f = Fixture::new("teardown-gone-without-record");
        let vcs = GitVcs::default();
        let options = IndexOptions { indexed_at: Some(1_000), threads: 1, resolve: false, git: Some(&vcs), ..Default::default() };
        let base = Store::open_writer(&database_path(&f.main)).unwrap();
        assert!(index_repo(&f.main, &base, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        let commit = git(&f.main, &["rev-parse", "HEAD"]);
        let rec = register_project_over(&f.state, &f.root, &RegisterOptions {
            base: Some(f.main.to_string_lossy().into_owned()),
            kind: Some(ProjectKind::Overlay),
            ..Default::default()
        }, &vcs).unwrap();
        let layer = layer_path(&f.state, &rec.root);
        let overlay = LayeredStore::create(&database_path(&f.root), Box::new(Store::open_reader(base.path()).unwrap())).unwrap();
        let (_, built) = build_overlay(overlay, base.content_revision().unwrap(), &vcs, &f.root,
            &Revision(commit), &options, &mut |_| {}, None).unwrap();
        assert!(built.success);
        drop(base);
        let (mut wire, jobs, serving) = in_process_with(&f.state, |service| {
            let watch_options = service.watch_options.clone();
            service.watch_options = Arc::new(move || {
                let mut options = watch_options();
                options.watch.probe.env.get_or_insert_with(Default::default).insert("CCTING_NO_WATCH".into(), "1".into());
                options
            });
        });
        let ensured = wire.request("ensure", json!({"projectPath": rec.root}));
        assert_eq!(ensured["result"]["kind"], "ready", "{ensured}");
        assert!(jobs.wait_ended_ok("catch-up", &rec.root), "{:?}", jobs.all());
        assert!(layer.is_file());
        fs::remove_file(record_path(&f.state, &rec.root)).unwrap();
        assert!(layer.is_file());
        fs::remove_dir_all(&f.root).unwrap();
        let reply = wire.request("catchUpLayer", json!({"root": rec.root, "timeoutMs": 600_000}));
        assert_eq!(reply["ok"], false, "{reply}");
        assert!(wait_until(|| !layer.exists()), "{reply} {:?}", jobs.all());
        wire.close();
        serving.join().unwrap();
        assert!(!f.root.exists());
    });
}

#[test]
fn zit_unlisted_directory_is_unregistered() {
    guarded(|| {
        let f = Fixture::new("teardown-unlisted");
        let rec = f.register(false, None);
        f.prune();
        let report = sweep_worktrees(&f.state, &GitVcs::default(), &|_| Ok(()));
        assert_eq!(report.torn, vec![rec.root]);
        assert!(report.failures.is_empty());
        assert!(registered_project_of(&f.state, &f.root).is_none());
        assert!(f.root.join("app.rs").exists());
    });
}

#[test]
fn zit_matching_seed_is_released_deleted_and_unregistered() {
    guarded(|| {
        let f = Fixture::new("teardown-matching");
        let nonce = f.index();
        let rec = f.register(true, Some(nonce));
        f.prune();
        let released = RefCell::new(Vec::new());
        let report = sweep_worktrees(&f.state, &GitVcs::default(), &|root| {
            released.borrow_mut().push(root.to_owned());
            Ok(())
        });
        assert_eq!(report.torn, vec![rec.root.clone()]);
        assert_eq!(*released.borrow(), vec![rec.root]);
        assert!(!f.root.join(DEFAULT_INDEX_DIR).exists());
        assert!(f.root.join("app.rs").exists());
        assert!(registered_project_of(&f.state, &f.root).is_none());
    });
}

#[cfg(unix)]
#[test]
fn zit_teardown_leaves_linked_index_target_unchanged() {
    guarded(|| {
        let f = Fixture::new("teardown-linked-index");
        let nonce = f.index();
        let rec = f.register(true, Some(nonce));
        let index = f.root.join(DEFAULT_INDEX_DIR);
        let target = f.tree.root.join("linked-index-target");
        fs::rename(&index, &target).unwrap();
        std::os::unix::fs::symlink(&target, &index).unwrap();
        f.prune();
        let snapshot = || {
            let mut entries: Vec<_> = fs::read_dir(&target).unwrap().map(|entry| {
                let entry = entry.unwrap();
                (entry.file_name(), fs::read(entry.path()).unwrap())
            }).collect();
            entries.sort();
            entries
        };
        let before = snapshot();
        assert_eq!(tear_down_root(&f.state, &GitVcs::default(), &rec, &|_| Ok(())), Ok(true));
        assert!(fs::symlink_metadata(&index).is_ok_and(|m| m.file_type().is_symlink()));
        assert_eq!(snapshot(), before, "linked target entries or bytes changed");
    });
}

#[test]
fn zit_unseeded_index_is_left_when_unregistered() {
    guarded(|| {
        let f = Fixture::new("teardown-unseeded");
        f.index();
        let rec = f.register(false, None);
        f.prune();
        let report = sweep_worktrees(&f.state, &GitVcs::default(), &|_| Ok(()));
        assert_eq!(report.torn, vec![rec.root]);
        assert!(database_path(&f.root).is_file());
        assert!(registered_project_of(&f.state, &f.root).is_none());
    });
}

#[test]
fn zit_different_seed_nonce_leaves_index() {
    guarded(|| {
        let f = Fixture::new("teardown-different-nonce");
        let nonce = f.index();
        let rec = f.register(true, Some(format!("other-{nonce}")));
        f.prune();
        let report = sweep_worktrees(&f.state, &GitVcs::default(), &|_| Ok(()));
        assert_eq!(report.torn, vec![rec.root]);
        assert!(database_path(&f.root).is_file());
        assert!(registered_project_of(&f.state, &f.root).is_none());
    });
}

#[test]
fn zit_live_worktree_settles_missing_common_dir() {
    guarded(|| {
        let f = Fixture::new("teardown-settle");
        let rec = register_project(&f.state, &f.root, &RegisterOptions::default()).unwrap();
        assert_eq!(rec.common_dir, None);
        let report = sweep_worktrees(&f.state, &GitVcs::default(), &|_| panic!("live root released"));
        assert!(report.torn.is_empty());
        assert!(report.failures.is_empty());
        let after = registered_project_of(&f.state, &f.root).unwrap();
        assert_eq!(after.common_dir.as_deref(), f.common.to_str());
        assert_eq!(after.root, rec.root);
        assert_eq!(after.flags, rec.flags);
        assert_eq!(after.seed_nonce, rec.seed_nonce);
        assert_eq!(after.registered_at, rec.registered_at);
    });
}

#[test]
fn zit_indeterminate_root_is_kept_without_release() {
    guarded(|| {
        let f = Fixture::new("teardown-indeterminate");
        f.index();
        let rec = register_project(&f.state, &f.root, &RegisterOptions::default()).unwrap();
        f.prune();
        let before = fs::read(record_path(&f.state, &rec.root)).unwrap();
        let report = sweep_worktrees(&f.state, &GitVcs::default(), &|_| panic!("indeterminate root released"));
        assert!(report.torn.is_empty());
        assert!(report.failures.is_empty());
        assert_eq!(fs::read(record_path(&f.state, &rec.root)).unwrap(), before);
        assert!(database_path(&f.root).is_file());
    });
}

#[test]
fn zit_common_dir_that_is_not_a_repository_is_indeterminate() {
    guarded(|| {
        let f = Fixture::new("teardown-non-repository-common");
        let nonce = f.index();
        f.prune();
        let not_git = f.main.join("notgit");
        fs::create_dir(&not_git).unwrap();
        let rec = register_project(&f.state, &f.root, &RegisterOptions {
            seeded: true,
            seed_nonce: Some(nonce),
            common_dir: Some(not_git.to_string_lossy().into_owned()),
            ..Default::default()
        }).unwrap();
        let record = record_path(&f.state, &rec.root);
        let before = fs::read(&record).unwrap();
        assert_eq!(judge_root(&GitVcs::default(), &rec), TeardownVerdict::Indeterminate);
        let released = RefCell::new(Vec::new());
        let report = sweep_worktrees(&f.state, &GitVcs::default(), &|root| {
            released.borrow_mut().push(root.to_owned());
            Ok(())
        });
        assert!(report.torn.is_empty());
        assert!(report.failures.is_empty());
        assert!(released.borrow().is_empty());
        assert_eq!(fs::read(record).unwrap(), before);
        assert!(database_path(&f.root).is_file());
    });
}

#[cfg(unix)]
#[test]
fn zit_dangling_git_link_root_is_indeterminate_and_kept() {
    guarded(|| {
        let f = Fixture::new("teardown-dangling-link");
        let root = f.root.join("pinned");
        fs::create_dir(&root).unwrap();
        std::os::unix::fs::symlink(root.join("missing"), root.join(".git")).unwrap();
        register_project(&f.state, &root, &RegisterOptions::default()).unwrap();
        let rec = pin_project(&f.state, &root).unwrap();
        let record = record_path(&f.state, &rec.root);
        let before = fs::read(&record).unwrap();
        assert_eq!(judge_root(&GitVcs::default(), &rec), TeardownVerdict::Indeterminate);
        let report = sweep_worktrees(&f.state, &GitVcs::default(), &|_| panic!("indeterminate root released"));
        assert!(report.torn.is_empty());
        assert!(report.failures.is_empty());
        assert_eq!(fs::read(record).unwrap(), before);
        assert_eq!(registered_project_of(&f.state, &root), Some(rec));
    });
}

#[cfg(unix)]
#[test]
fn zit_same_directory_via_symlink_is_live() {
    guarded(|| {
        let f = Fixture::new("teardown-identity");
        let mut rec = f.register(false, None);
        let alias = f.tree.root.join("alias");
        std::os::unix::fs::symlink(&f.root, &alias).unwrap();
        rec.root = alias.to_string_lossy().into_owned();
        assert_eq!(judge_root(&GitVcs::default(), &rec), TeardownVerdict::Live { common_dir: None });
        assert!(registered_project_of(&f.state, &f.root).is_some());
    });
}

#[test]
fn zit_release_failure_keeps_record_and_index() {
    guarded(|| {
        let f = Fixture::new("teardown-release-failure");
        let nonce = f.index();
        let rec = f.register(true, Some(nonce));
        f.prune();
        let before = fs::read(record_path(&f.state, &rec.root)).unwrap();
        let error = tear_down_root(&f.state, &GitVcs::default(), &rec, &|_| Err("release failed".into())).unwrap_err();
        assert_eq!(error, format!("could not release {}: release failed", rec.root));
        assert_eq!(fs::read(record_path(&f.state, &rec.root)).unwrap(), before);
        assert!(database_path(&f.root).is_file());
    });
}

#[test]
fn zit_registration_changed_during_release_is_kept() {
    guarded(|| {
        let f = Fixture::new("teardown-reregister");
        let nonce = f.index();
        let rec = f.register(true, Some(nonce));
        f.prune();
        let removed = tear_down_root(&f.state, &GitVcs::default(), &rec, &|root| {
            assert_eq!(root, rec.root);
            pin_project(&f.state, &f.root).unwrap();
            Ok(())
        }).unwrap();
        assert!(!removed);
        assert_eq!(registered_project_of(&f.state, &f.root).unwrap().flags, 3);
        assert!(database_path(&f.root).is_file());
    });
}

#[test]
fn zit_worktree_restored_during_release_is_kept() {
    guarded(|| {
        let f = Fixture::new("teardown-restored");
        let rec = f.register(false, None);
        git(&f.main, &["worktree", "remove", "--force", "../wt"]);
        fs::create_dir(&f.root).unwrap();
        let removed = tear_down_root(&f.state, &GitVcs::default(), &rec, &|_| {
            fs::remove_dir(&f.root).unwrap();
            git(&f.main, &["worktree", "add", "-q", "--detach", "../wt", "HEAD"]);
            Ok(())
        }).unwrap();
        assert!(!removed);
        assert_eq!(registered_project_of(&f.state, &f.root), Some(rec));
        assert!(f.root.join("app.rs").exists());
    });
}

#[test]
fn zit_pinned_gone_is_removed_and_pinned_live_is_unchanged() {
    guarded(|| {
        let f = Fixture::new("teardown-pinned");
        f.register(false, None);
        let gone = pin_project(&f.state, &f.root).unwrap();
        let live = register_project(&f.state, &f.main, &RegisterOptions {
            common_dir: Some(f.common.to_string_lossy().into_owned()), ..Default::default()
        }).unwrap();
        pin_project(&f.state, &f.main).unwrap();
        let live_file = record_path(&f.state, &live.root);
        let before = fs::read(&live_file).unwrap();
        f.prune();
        let report = sweep_worktrees(&f.state, &GitVcs::default(), &|_| Ok(()));
        assert_eq!(report.torn, vec![gone.root]);
        assert!(registered_project_of(&f.state, &f.root).is_none());
        assert_eq!(fs::read(live_file).unwrap(), before);
    });
}

#[test]
fn zit_maintenance_releases_held_root_with_missing_database() {
    guarded(|| {
        let f = Fixture::new("teardown-held");
        f.index();
        let root = f.root.to_string_lossy().into_owned();
        let (mut wire, _, serving) = in_process(&f.state);
        assert_eq!(wire.request("ensure", json!({"projectPath": root}))["result"]["kind"], "ready");
        assert_eq!(wire.request("caughtUp", json!({"root": root}))["ok"], true);
        assert!(read_writer_lock(&f.root, WRITER_LOCK_FILE).is_some());
        fs::remove_file(database_path(&f.root)).unwrap();
        let reply = wire.request("runMaintenance", json!({}));
        assert_eq!(reply["ok"], true, "{reply}");
        let report: MaintenanceReport = serde_json::from_value(reply["result"].clone()).unwrap();
        assert!(report.steps.iter().any(|step| step.step == "maintain-remove-gone" && matches!(step.outcome, StepOutcome::Done(_))));
        assert!(read_writer_lock(&f.root, WRITER_LOCK_FILE).is_none());
        assert!(f.root.join("app.rs").is_file());
        assert!(f.root.join(DEFAULT_INDEX_DIR).is_dir());
        wire.close();
        serving.join().unwrap();
    });
}
