// codechi:test rit
//! Index requests through a client talking to a real builder child.

use std::path::Path;
use std::process::{Child, Command};
use std::sync::{mpsc, Arc, Mutex};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use ::builder::{EnsureOutcome, InitAnswer, RemoveAnswer};
use ::builder_process::BuilderClient;
use ::store::location::{DEFAULT_INDEX_DIR, GITIGNORE_CONTENT};
use ::store::{location::database_path, Store};
use ::watch_sync::WatchSyncError;

use crate::builder_process_support::{client_options, index, writer_pid, BUILDER_NO_WATCH, LIMIT};
use crate::builder_service_support::{options, JobLines};
use crate::support::{temp_tree, write};
use crate::test_client::TestClient;

fn client(state: &Path) -> TestClient {
    let mut options = client_options(state, LIMIT);
    options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    TestClient::start(options)
}

fn hold(client: &BuilderClient, root: &str) {
    assert_eq!(client.ensure(root, None), EnsureOutcome::Ready { root: root.to_string() });
    client.caught_up(root);
}

fn has_file(repo: &Path, path: &str) -> bool {
    Store::open_reader(&database_path(repo)).unwrap().file_by_path(path).unwrap().is_some()
}

#[test]
fn zit_init_builds_a_new_root_and_answers_when_done() {
    let tree = temp_tree("builder-init-new");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let guard = client(&tree.root.join("state"));
    let answer = guard.client.as_ref().unwrap().init(&repo.to_string_lossy()).unwrap();

    let InitAnswer::Built { build, schemaless_rebuilt } = answer else {
        panic!("expected a completed build: {answer:?}")
    };
    assert!(!schemaless_rebuilt);
    assert!(build.success);
    assert_eq!(build.files_indexed, 1);
    assert!(database_path(&repo).is_file());
    assert!(has_file(&repo, "src/a.rs"));
}

#[test]
fn zit_init_makes_the_folder_and_its_gitignore() {
    let tree = temp_tree("builder-init-folder");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let guard = client(&tree.root.join("state"));
    assert!(matches!(guard.client.as_ref().unwrap().init(&repo.to_string_lossy()).unwrap(), InitAnswer::Built { .. }));

    let folder = repo.join(DEFAULT_INDEX_DIR);
    assert!(folder.is_dir());
    assert_eq!(std::fs::read_to_string(folder.join(".gitignore")).unwrap(), GITIGNORE_CONTENT);
}

#[test]
fn zit_init_on_an_initialized_root_answers_already_initialized() {
    let tree = temp_tree("builder-init-existing");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    let store = Store::open_writer(&database_path(&repo)).unwrap();
    store.set_metadata("init_test_marker", "preserved", 1).unwrap();
    store.close().unwrap();
    let root = repo.to_string_lossy().into_owned();
    let guard = client(&tree.root.join("state"));

    assert_eq!(
        guard.client.as_ref().unwrap().init(&root).unwrap(),
        InitAnswer::AlreadyInitialized { root: root.clone() }
    );
    assert_eq!(guard.client.as_ref().unwrap().ensure(&root, None), EnsureOutcome::Ready { root });
    assert_eq!(
        Store::open_reader(&database_path(&repo)).unwrap().metadata("init_test_marker").unwrap().as_deref(),
        Some("preserved")
    );
}

#[test]
fn zit_queued_init_answers_already_initialized_when_index_finishes_before_start() {
    let tree = temp_tree("builder-init-queued-existing");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    crate::support::git(&repo, &["init", "-q"]);
    crate::support::git(&repo, &["add", "."]);
    crate::support::git(&repo, &["commit", "-q", "-m", "fixture"]);
    crate::support::git(&repo, &["worktree", "add", "-q", "--detach", "../blocker"]);
    let blocker = tree.root.join("blocker");
    index(&repo);
    let root = std::fs::canonicalize(&repo).unwrap().to_string_lossy().into_owned();
    let blocker_root = std::fs::canonicalize(&blocker).unwrap().to_string_lossy().into_owned();
    let fixture = tree.root.join("fixture");
    write(&fixture, "src/a.rs", "pub fn a() {}\n");
    index(&fixture);
    let store = Store::open_writer(&database_path(&fixture)).unwrap();
    store.set_metadata("init_test_marker", "preserved", 1).unwrap();
    store.close().unwrap();
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&tree.root.join("state"), send, jobs);
    let (entered, started) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let forward = opts.job_log.clone();
    let start = format!(" job start seed {blocker_root}");
    opts.job_log = Arc::new(move |line| {
        forward(line);
        if line.ends_with(&start) {
            let _ = entered.send(());
            let _ = released.lock().unwrap().recv_timeout(LIMIT);
        }
    });
    let service = ::builder::BuilderService::start(opts).unwrap();
    let answer = std::thread::scope(|scope| {
        let service_ref = &service;
        scope.spawn(move || service_ref.seed_worktree(Path::new(&blocker_root)));
        started.recv_timeout(LIMIT).unwrap();
        std::fs::remove_file(database_path(&repo)).unwrap();
        let service_ref = &service;
        let init_root = root.clone();
        scope.spawn(move || service_ref.handle(::builder::BuilderRequest::Init { id: 1, root: init_root, folder: None }));
        assert!(crate::builder_process_support::wait_until(|| service.queue_state().waiting.iter().any(|job| job.root == root && job.kind == ::builder::JobKind::ColdBuild)), "init did not queue: {:?}", service.queue_state());
        std::fs::copy(database_path(&fixture), database_path(&repo)).unwrap();
        release.send(()).unwrap();
        loop {
            let line = messages.recv_timeout(LIMIT).unwrap();
            let value: serde_json::Value = serde_json::from_str(&line).unwrap();
            if value["id"] == 1 { break value; }
        }
    });
    service.stop(LIMIT);
    assert_eq!(answer["ok"], true, "{answer}");
    let answer: InitAnswer = serde_json::from_value(answer["result"].clone()).unwrap();
    assert_eq!(answer, InitAnswer::AlreadyInitialized { root });
    assert_eq!(Store::open_reader(&database_path(&repo)).unwrap().metadata("init_test_marker").unwrap().as_deref(), Some("preserved"));
}

#[test]
fn zit_init_leaves_a_database_that_is_not_an_index_untouched() {
    let cases = [("junk", b"hello".to_vec()), ("key-refused", vec![b'x'; 4096])];
    let mut failed = Vec::new();
    for (name, bytes) in cases {
        let result = std::panic::catch_unwind(|| {
            let tree = temp_tree(&format!("builder-init-{name}"));
            let repo = tree.root.join("repo");
            let folder = repo.join(DEFAULT_INDEX_DIR);
            let path = database_path(&repo);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(&path, &bytes).unwrap();
            match name {
                "junk" => assert!(::store::location::has_foreign_db_file(&repo), "{name}"),
                "key-refused" => assert!(::store::location::has_key_refused_db_file(&repo), "{name}"),
                _ => unreachable!(),
            }
            let entries = || {
                let mut names: Vec<_> =
                    std::fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().file_name()).collect();
                names.sort();
                names
            };
            let before = entries();
            let guard = client(&tree.root.join("state"));
            let answer = guard.client.as_ref().unwrap().init(&repo.to_string_lossy());
            assert!(
                matches!(&answer, Err(WatchSyncError::Failed(msg)) if msg.contains(&path.display().to_string())),
                "{name}: {answer:?}"
            );
            assert_eq!(std::fs::read(&path).unwrap(), bytes, "{name}: database bytes changed");
            assert!(!folder.join(".gitignore").exists(), "{name}: .gitignore created");
            assert_eq!(entries(), before, "{name}: directory entries changed");
        });
        if result.is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn zit_init_rebuilds_a_database_left_without_its_schema() {
    let tree = temp_tree("builder-init-schemaless");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let path = database_path(&repo);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"").unwrap();
    assert!(::store::location::has_schemaless_db(&repo));
    let guard = client(&tree.root.join("state"));

    let answer = guard.client.as_ref().unwrap().init(&repo.to_string_lossy()).unwrap();
    let InitAnswer::Built { build, schemaless_rebuilt } = answer else {
        panic!("expected a completed build: {answer:?}")
    };
    assert!(schemaless_rebuilt);
    assert!(build.success);
    assert_eq!(build.files_indexed, 1);
    assert!(has_file(&repo, "src/a.rs"));
    assert!(::store::location::is_initialized(&repo));
}

#[test]
fn zit_init_keeps_schemaless_database_when_foreign_writer_holds_it() {
    let tree = temp_tree("builder-init-schemaless-foreign-writer");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let path = database_path(&repo);
    let folder = path.parent().unwrap();
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(&path, b"").unwrap();
    assert!(::store::location::has_schemaless_db(&repo));
    let foreign = ForeignProcess::start();
    foreign.lock(folder, "writer.pid");
    let lock_path = folder.join("writer.pid");
    let lock_before = std::fs::read(&lock_path).unwrap();
    let holder: ::host_lock::writer::WriterLockInfo = serde_json::from_slice(&lock_before).unwrap();
    let message = ::host_lock::writer::writer_lock_held_message(Some(&holder), &lock_path);
    let guard = client(&tree.root.join("state"));

    let answer = guard.client.as_ref().unwrap().init(&repo.to_string_lossy());
    assert_eq!(answer, Err(WatchSyncError::LockUnavailable(message)));
    assert!(path.is_file(), "schemaless database was discarded");
    assert_eq!(std::fs::read(&path).unwrap(), b"");
    assert_eq!(std::fs::read(&lock_path).unwrap(), lock_before);
}

#[cfg(unix)]
#[test]
fn zit_init_builds_home_with_a_real_file_error_and_releases_building() {
    use serde_json::json;

    let tree = temp_tree("builder-init-home-file-error");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let repo = std::fs::canonicalize(repo).unwrap();
    let root = repo.to_str().unwrap();
    std::fs::set_permissions(repo.join("src/a.rs"), std::fs::Permissions::from_mode(0o000)).unwrap();
    let (mut wire, _, serving) = crate::builder_service_support::in_process_with(&tree.root.join("state"), |options| {
        options.home = Some(repo.clone());
    });

    let reply = wire.request("init", json!({ "root": root }));
    std::fs::set_permissions(repo.join("src/a.rs"), std::fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(reply["ok"], true, "{reply}");
    let answer: InitAnswer = serde_json::from_value(reply["result"].clone()).unwrap();
    let InitAnswer::Built { build, schemaless_rebuilt } = answer else {
        panic!("expected a completed build: {answer:?}")
    };
    assert!(!schemaless_rebuilt);
    assert_eq!(build.files_errored, 1);
    assert!(build.success);
    assert_ne!(wire.request("ensure", json!({ "projectPath": root }))["result"]["kind"], "building");
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_index_rebuilds_a_held_root_and_answers_when_done() {
    let tree = temp_tree("builder-index-held");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    let root = repo.to_string_lossy().into_owned();
    let guard = client(&tree.root.join("state"));
    let client = guard.client.as_ref().unwrap();
    hold(client, &root);
    assert_eq!(writer_pid(&repo), client.pid());
    write(&repo, "src/b.rs", "pub fn b() {}\n");

    let answer = client.index(&root, false).unwrap();
    assert!(answer.success);
    assert_eq!(answer.files_indexed, 2);
    assert!(has_file(&repo, "src/a.rs"));
    assert!(has_file(&repo, "src/b.rs"));
}

#[test]
fn zit_sync_reply_carries_the_full_sync_result() {
    let tree = temp_tree("builder-sync-result");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn old_a() {}\n");
    index(&repo);
    let root = repo.to_string_lossy().into_owned();
    let guard = client(&tree.root.join("state"));
    let client = guard.client.as_ref().unwrap();
    hold(client, &root);
    write(&repo, "src/a.rs", "pub fn changed_a() {}\n");
    write(&repo, "src/b.rs", "pub fn b() {}\n");

    let answer = client.sync_result(&root).expect("held root returns a sync result");
    assert!(answer.success);
    assert!(!answer.cancelled);
    assert_eq!(answer.modified, ["src/a.rs"]);
    assert_eq!(answer.added, ["src/b.rs"]);
    assert!(answer.removed.is_empty());
    assert!(answer.failed.is_empty());
    assert!(has_file(&repo, "src/b.rs"));
    let store = Store::open_reader(&database_path(&repo)).unwrap();
    assert!(!store.nodes_by_name("changed_a").unwrap().is_empty());
    assert!(store.nodes_by_name("old_a").unwrap().is_empty());
}

#[test]
fn zit_remove_index_under_a_held_root_releases_it_and_removes_the_index() {
    let tree = temp_tree("builder-remove-index");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    let root = repo.to_string_lossy().into_owned();
    let guard = client(&tree.root.join("state"));
    let client = guard.client.as_ref().unwrap();
    hold(client, &root);
    let pid = client.pid().unwrap();
    assert_eq!(writer_pid(&repo), Some(pid));

    assert_eq!(client.remove_index(&root).unwrap(), RemoveAnswer { removed: true, ..Default::default() });
    assert!(!repo.join(DEFAULT_INDEX_DIR).exists());
    assert_ne!(writer_pid(&repo), Some(pid));
    assert!(matches!(client.sync_result(&root), Err(WatchSyncError::NotHeld(_))));
}

#[test]
fn zit_remove_index_keeps_and_names_foreign_entries() {
    let mut failed = Vec::new();
    for name in ["keep.txt", "rebuild/stray.txt"] {
        let result = std::panic::catch_unwind(|| {
            let tree = temp_tree("builder-remove-index-foreign");
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            index(&repo);
            let folder = repo.join(DEFAULT_INDEX_DIR);
            write(&folder, name, "foreign bytes");
            let root = repo.to_string_lossy().into_owned();
            let guard = client(&tree.root.join("state"));
            let client = guard.client.as_ref().unwrap();

            assert_eq!(
                client.remove_index(&root).unwrap(),
                RemoveAnswer {
                    removed: true,
                    kept: vec![name.to_string()],
                    kept_reasons: [(name.to_string(), "foreign".to_string())].into(),
                    unlinked: vec![],
                },
                "{name}"
            );
            assert_eq!(std::fs::read(folder.join(name)).unwrap(), b"foreign bytes", "{name}");
            assert!(!database_path(&repo).exists(), "{name}");
            assert!(folder.is_dir(), "{name}");
            if name.starts_with("rebuild/") {
                assert!(folder.join("rebuild").is_dir(), "{name}");
            }
        });
        if result.is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn zit_remove_index_keeps_foreign_stores_and_their_bytes() {
    #[cfg(unix)]
    struct RestorePermissions(std::path::PathBuf);
    #[cfg(unix)]
    impl Drop for RestorePermissions {
        fn drop(&mut self) {
            let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o600));
        }
    }

    let mut failed = Vec::new();
    for (name, side, version) in [
        ("journal", Some("ccting.db-journal"), None),
        ("wal", Some("ccting.db-wal"), None),
        ("sqlite-user-version-0", None, Some(0)),
        ("sqlite-user-version-7", None, Some(7)),
        #[cfg(unix)]
        ("probe-unknown", None, None),
    ] {
        let result = std::panic::catch_unwind(|| {
            #[cfg(unix)]
            if name == "probe-unknown" && Command::new("id").arg("-u").output().unwrap().stdout == b"0\n" {
                return;
            }
            let tree = temp_tree(&format!("builder-remove-foreign-{name}"));
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            let folder = repo.join(DEFAULT_INDEX_DIR);
            std::fs::create_dir_all(&folder).unwrap();
            if let Some(version) = version {
                let connection = rusqlite::Connection::open(folder.join("ccting.db")).unwrap();
                connection.execute_batch("PRAGMA journal_mode=DELETE; CREATE TABLE notes(x);").unwrap();
                connection.pragma_update(None, "user_version", version).unwrap();
                connection.close().unwrap();
            } else {
                let bytes: Vec<u8> = (0..4096u32).map(|i| (i * 31 + 7) as u8).collect();
                std::fs::write(folder.join("ccting.db"), bytes).unwrap();
                if let Some(side) = side {
                    let side_bytes = if side == "ccting.db-journal" {
                        let mut journal = vec![0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7];
                        journal.extend([0u8; 504]);
                        journal
                    } else {
                        b"side".to_vec()
                    };
                    std::fs::write(folder.join(side), side_bytes).unwrap();
                }
            }
            let snapshot = || {
                let mut entries: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|entry| {
                    let entry = entry.unwrap();
                    (entry.file_name(), std::fs::read(entry.path()).unwrap())
                }).collect();
                entries.sort();
                entries
            };
            let before = snapshot();
            let guard = client(&tree.root.join("state"));
            let root = repo.to_string_lossy().into_owned();
            #[cfg(unix)]
            let restore = if name == "probe-unknown" {
                let path = folder.join("ccting.db");
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
                Some(RestorePermissions(path))
            } else {
                None
            };
            let answer = guard.client.as_ref().unwrap().remove_index(&root);
            #[cfg(unix)]
            drop(restore);
            let mut kept = vec!["ccting.db".to_string()];
            if let Some(side) = side {
                kept.push(side.to_string());
            }
            assert_eq!(answer, Ok(RemoveAnswer {
                removed: true,
                kept: kept.clone(),
                kept_reasons: kept.into_iter().map(|entry| (entry, "foreign".to_string())).collect(),
                unlinked: vec![],
            }), "{name}");
            assert_eq!(snapshot(), before, "{name}: directory entries or bytes changed");
        });
        if result.is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[cfg(windows)]
#[test]
fn zit_remove_index_stops_in_order_at_an_open_file() {
    use std::os::windows::fs::OpenOptionsExt;

    let mut failed = Vec::new();
    for name in [".gitignore", "ccting.db"] {
        let result = std::panic::catch_unwind(|| {
            let tree = temp_tree(&format!("builder-remove-open-{name}"));
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            index(&repo);
            let folder = repo.join(DEFAULT_INDEX_DIR);
            write(&folder, ".gitignore", GITIGNORE_CONTENT);
            let root = repo.to_string_lossy().into_owned();
            let guard = client(&tree.root.join("state"));
            let client = guard.client.as_ref().unwrap();
            let open = std::fs::OpenOptions::new().read(true).share_mode(1).open(folder.join(name)).unwrap();

            let answer = client.remove_index(&root);
            assert!(matches!(&answer, Err(WatchSyncError::Failed(m)) if m.contains(name)), "{name}: {answer:?}");
            assert!(database_path(&repo).exists(), "{name}: store removed");
            if name == "ccting.db" {
                assert!(!folder.join(".gitignore").exists(), "{name}: earlier entry remains");
            }
            drop(open);
        });
        if result.is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

const ALT: Option<&str> = Some("cg-alt");

struct ForeignProcess(Child);

impl ForeignProcess {
    fn start() -> Self {
        Self(Command::new("sleep").arg("600").spawn().unwrap())
    }

    fn lock(&self, folder: &Path, name: &str) {
        std::fs::write(folder.join(name), format!(r#"{{"pid":{},"mode":"rebuild"}}"#, self.0.id())).unwrap();
    }
}

impl Drop for ForeignProcess {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn build(client: &BuilderClient, root: &str, init: bool, quiet: bool) -> ::builder::BuildAnswer {
    if init {
        let InitAnswer::Built { build, .. } = client.init_in(root, ALT).unwrap() else {
            panic!("expected a new build")
        };
        build
    } else {
        client.index_in(root, ALT, quiet).unwrap()
    }
}

macro_rules! released_case {
    ($name:ident, $operation:literal) => {
        #[test]
        fn $name() {
            let tree = temp_tree(stringify!($name));
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            let root = repo.to_str().unwrap();
            let guard = client(&tree.root.join("state"));
            let client = guard.client.as_ref().unwrap();
            if $operation != "init" {
                assert!(build(client, root, true, false).success);
            }
            if $operation == "index" {
                assert_eq!(client.ensure_in(root, None, ALT), EnsureOutcome::Ready { root: root.into() });
                client.caught_up_in(root, ALT);
            }
            match $operation {
                "init" => assert!(build(client, root, true, false).success),
                "index" => assert!(build(client, root, false, false).success),
                "remove" => assert!(client.remove_index_in(root, ALT).unwrap()),
                _ => unreachable!(),
            }
            let folder = repo.join("cg-alt");
            assert!(!folder.join("writer.pid").exists());
            assert!(!folder.join("rebuild.pid").exists());
            assert!(client.freshness_in(root, ALT).is_none());
            if $operation == "remove" {
                assert!(!folder.exists());
            } else {
                assert!(folder.is_dir());
            }
        }
    };
}
released_case!(zit_init_releases_named_folder_locks, "init");
released_case!(zit_index_releases_named_folder_locks, "index");
released_case!(zit_remove_releases_named_folder_locks, "remove");

macro_rules! held_during_build_case {
    ($name:ident, $init:literal) => {
        #[test]
        fn $name() {
            let tree = temp_tree(stringify!($name));
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            let root = repo.to_str().unwrap();
            let state = tree.root.join("state");
            if !$init {
                let guard = client(&state);
                assert!(build(guard.client.as_ref().unwrap(), root, true, false).success);
            }
            let mut options = client_options(&state, LIMIT);
            options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
            options.envs.push(("CCTING_BUILDER_COLD_BUILD_DELAY_MS".into(), "3600000".into()));
            let guard = TestClient::start(options);
            let client = guard.client.as_ref().unwrap();
            let pid = client.pid().unwrap();
            let (parked, writer) = std::thread::scope(|scope| {
                scope.spawn(|| {
                    if $init {
                        let _ = client.init_in(root, ALT);
                    } else {
                        let _ = client.index_in(root, ALT, false);
                    }
                });
                let parked = crate::builder_process_support::wait_until(|| {
                    ["rebuild.pid", "writer.pid"].iter().all(|name|
                        ::builder::read_writer_lock_in(&repo, ALT, name).is_some_and(|lock| lock.pid == pid))
                });
                let writer = ::builder::read_writer_lock_in(&repo, ALT, "writer.pid").map(|lock| lock.pid);
                client.stop();
                (parked, writer)
            });
            assert!(parked, "build did not take the named rebuild lock");
            assert_eq!(writer, Some(pid), "writer must be held during the build");
        }
    };
}
held_during_build_case!(zit_init_holds_named_writer_during_build, true);
held_during_build_case!(zit_index_holds_named_writer_during_build, false);

macro_rules! foreign_remove_case {
    ($name:ident, $lock:literal) => {
        #[test]
        fn $name() {
            let tree = temp_tree(stringify!($name));
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            let root = repo.to_str().unwrap();
            let guard = client(&tree.root.join("state"));
            let client = guard.client.as_ref().unwrap();
            assert!(build(client, root, true, false).success);
            let folder = repo.join("cg-alt");
            std::fs::write(folder.join("marker"), b"keep").unwrap();
            let foreign = ForeignProcess::start();
            foreign.lock(&folder, $lock);
            let snapshot = || {
                let mut entries: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|entry| {
                    let entry = entry.unwrap();
                    (entry.file_name(), std::fs::read(entry.path()).unwrap())
                }).collect();
                entries.sort();
                entries
            };
            let before = snapshot();
            let lock_before = std::fs::read(folder.join($lock)).unwrap();
            let answer = client.remove_index_in(root, ALT);
            if $lock == "rebuild.pid" {
                assert_eq!(answer, Err(WatchSyncError::LockUnavailable(::builder::REBUILD_IN_PROGRESS_MESSAGE.into())));
            } else {
                let holder: ::host_lock::writer::WriterLockInfo = serde_json::from_slice(&lock_before).unwrap();
                let message = ::host_lock::writer::writer_lock_held_message(Some(&holder), &folder.join($lock));
                assert_eq!(answer, Err(WatchSyncError::LockUnavailable(message)));
            }
            assert_eq!(snapshot(), before);
        }
    };
}
foreign_remove_case!(zit_remove_refuses_foreign_writer, "writer.pid");
foreign_remove_case!(zit_remove_refuses_foreign_rebuild, "rebuild.pid");

#[test]
fn zit_remove_foreign_store_refuses_foreign_writer() {
    let tree = temp_tree("builder-remove-foreign-store-writer");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let folder = repo.join(DEFAULT_INDEX_DIR);
    std::fs::create_dir_all(&folder).unwrap();
    let bytes: Vec<u8> = (0..4096u32).map(|i| (i * 31 + 7) as u8).collect();
    std::fs::write(folder.join("ccting.db"), bytes).unwrap();
    let foreign = ForeignProcess::start();
    foreign.lock(&folder, "writer.pid");
    let snapshot = || {
        let mut entries: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|entry| {
            let entry = entry.unwrap();
            (entry.file_name(), std::fs::read(entry.path()).unwrap())
        }).collect();
        entries.sort();
        entries
    };
    let before = snapshot();
    let guard = client(&tree.root.join("state"));
    let answer = guard.client.as_ref().unwrap().remove_index(&repo.to_string_lossy());
    assert!(matches!(&answer, Err(WatchSyncError::LockUnavailable(m))
        if m.contains("Ting writer lock held by") && m.contains(&foreign.0.id().to_string())), "{answer:?}");
    assert_eq!(snapshot(), before, "foreign store directory entries or bytes changed");
}

macro_rules! foreign_build_case {
    ($name:ident, $init:literal) => {
        #[test]
        fn $name() {
            let tree = temp_tree(stringify!($name));
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            let root = repo.to_str().unwrap();
            let guard = client(&tree.root.join("state"));
            let client = guard.client.as_ref().unwrap();
            if !$init {
                assert!(build(client, root, true, false).success);
            }
            let folder = repo.join("cg-alt");
            std::fs::create_dir_all(&folder).unwrap();
            let foreign = ForeignProcess::start();
            foreign.lock(&folder, "rebuild.pid");
            if $init {
                assert_eq!(
                    client.init_in(root, ALT),
                    Err(WatchSyncError::LockUnavailable(::builder::REBUILD_IN_PROGRESS_MESSAGE.into()))
                );
            } else {
                let root = std::fs::canonicalize(&repo).unwrap();
                assert_eq!(client.index_in(root.to_str().unwrap(), ALT, false),
                    Err(WatchSyncError::LockUnavailable(format!("the index of {} is in use", root.display()))));
            }
            assert!(folder.join("rebuild.pid").is_file());
        }
    };
}
foreign_build_case!(zit_init_refuses_foreign_rebuild, true);
foreign_build_case!(zit_index_refuses_foreign_rebuild_as_before, false);

#[cfg(unix)]
macro_rules! error_log_case {
    ($name:ident, $init:literal, $error:literal) => {
        #[test]
        fn $name() {
            let tree = temp_tree(stringify!($name));
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            let root = repo.to_str().unwrap();
            let guard = client(&tree.root.join("state"));
            let client = guard.client.as_ref().unwrap();
            if !$init {
                assert!(build(client, root, true, false).success);
            }
            let folder = repo.join("cg-alt");
            std::fs::create_dir_all(&folder).unwrap();
            let log = folder.join("errors.log");
            std::fs::write(&log, b"old log\n").unwrap();
            if $error {
                std::fs::set_permissions(repo.join("src/a.rs"), std::fs::Permissions::from_mode(0o000)).unwrap();
            }
            let answer = build(client, root, $init, false);
            std::fs::set_permissions(repo.join("src/a.rs"), std::fs::Permissions::from_mode(0o644)).unwrap();
            if $error {
                assert_eq!(answer.files_errored, 1);
                let text = std::fs::read_to_string(&log).unwrap();
                let (header, body) = text.split_once('\n').unwrap();
                let stamp = header.strip_prefix("Ting Error Log - ").unwrap();
                assert_eq!(stamp.len(), 24);
                for (i, byte) in stamp.bytes().enumerate() {
                    match i {
                        4 | 7 => assert_eq!(byte, b'-'),
                        10 => assert_eq!(byte, b'T'),
                        13 | 16 => assert_eq!(byte, b':'),
                        19 => assert_eq!(byte, b'.'),
                        23 => assert_eq!(byte, b'Z'),
                        _ => assert!(byte.is_ascii_digit()),
                    }
                }
                assert_eq!(
                    body,
                    "1 files with errors\n\nsrc/a.rs: Failed to read file: Permission denied (os error 13)\n"
                );
            } else {
                assert_eq!(answer.files_errored, 0);
                assert!(!log.exists());
            }
        }
    };
}
#[cfg(unix)]
error_log_case!(zit_init_writes_errors_log, true, true);
#[cfg(unix)]
error_log_case!(zit_index_writes_errors_log, false, true);
#[cfg(unix)]
error_log_case!(zit_init_removes_clean_errors_log, true, false);
#[cfg(unix)]
error_log_case!(zit_index_removes_clean_errors_log, false, false);

#[cfg(unix)]
macro_rules! quiet_case {
    ($name:ident, $error:literal) => {
        #[test]
        fn $name() {
            let tree = temp_tree(stringify!($name));
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            let root = repo.to_str().unwrap();
            let guard = client(&tree.root.join("state"));
            let client = guard.client.as_ref().unwrap();
            assert!(build(client, root, true, false).success);
            let log = repo.join("cg-alt/errors.log");
            std::fs::write(&log, b"planted log\n").unwrap();
            if $error {
                std::fs::set_permissions(repo.join("src/a.rs"), std::fs::Permissions::from_mode(0o000)).unwrap();
            }
            let answer = build(client, root, false, true);
            std::fs::set_permissions(repo.join("src/a.rs"), std::fs::Permissions::from_mode(0o644)).unwrap();
            assert_eq!(answer.files_errored, usize::from($error));
            assert_eq!(std::fs::read(&log).unwrap(), b"planted log\n");
        }
    };
}
#[cfg(unix)]
quiet_case!(zit_quiet_clean_index_preserves_errors_log, false);
#[cfg(unix)]
quiet_case!(zit_quiet_errored_index_preserves_errors_log, true);
