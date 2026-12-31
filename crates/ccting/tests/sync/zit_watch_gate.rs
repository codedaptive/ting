// codechi:test zit
use std::collections::HashMap;
use std::path::Path;
use std::sync::{mpsc, Arc, Mutex};

use ::builder::{BuilderRequest, BuilderService, EnsureOutcome, FreshnessCheck, InitAnswer, WatchKind};
use ::index::{index_repo, NoSearchSink, INDEXED_AT_COMMIT_KEY};
use ::repo_state::GitVcs;
use ::store::{location::database_path, Store};
use ::watcher::{WatchOptions, WatchProbe};
use ::watch_sync::WatchSyncOptions;

use crate::builder_process_support::{builder_log, client_options, job_ended_ok, wait_for, BUILDER_NO_WATCH, LIMIT};
use crate::builder_service_support::{options as service_options, JobLines};
use crate::support::{git, options as index_options, temp_tree, write};
use crate::test_client::TestClient;

struct Service {
    service: BuilderService,
    jobs: Arc<JobLines>,
    log: Arc<Mutex<Vec<String>>>,
}

impl Service {
    fn start(state: &Path, watch: Option<&str>, no_watch: bool) -> Self {
        let jobs = Arc::new(JobLines::default());
        let log = Arc::new(Mutex::new(Vec::new()));
        let (send, _messages) = mpsc::channel();
        let mut options = service_options(state, send, jobs.clone());
        let lines = log.clone();
        options.log = Arc::new(move |line| lines.lock().unwrap().push(line.to_string()));
        let mut env = HashMap::new();
        if let Some(value) = watch {
            env.insert("CCTING_WATCH".to_string(), value.to_string());
        }
        if no_watch {
            env.insert("CCTING_NO_WATCH".to_string(), "1".to_string());
        }
        options.watch_options = Arc::new(move || WatchSyncOptions {
            watch: WatchOptions {
                probe: WatchProbe { env: Some(env.clone()), is_wsl: Some(false) },
                ..WatchOptions::default()
            },
            ..WatchSyncOptions::default()
        });
        let service = BuilderService::start(options).unwrap();
        Self { service, jobs, log }
    }

    fn hold(&self, root: &Path) {
        let root = root.to_str().unwrap().to_string();
        self.service.handle(BuilderRequest::Ensure { id: 1, project_path: root.clone(), anchor_root: None, folder: None });
        self.service.handle(BuilderRequest::CaughtUp { id: 2, root: root.clone(), folder: None });
        assert!(wait_for(|| self.service.freshness_in(Path::new(&root), None).is_some()));
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        self.service.stop(LIMIT);
    }
}

fn repo(root: &Path, kind: &str) {
    write(root, "src/a.rs", "pub fn a() {}\n");
    if kind != "flat" {
        git(root, &["init", "-q"]);
        if kind == "committed" {
            git(root, &["add", "."]);
            git(root, &["commit", "-q", "-m", "initial"]);
        }
    } else {
        assert!(root.ancestors().all(|parent| !parent.join(".git").exists()));
    }
}

fn index(root: &Path) {
    let store = Store::open_writer(&database_path(root)).unwrap();
    assert!(index_repo(root, &store, &index_options(&GitVcs::default()), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
}

fn indexed_head(root: &Path) -> Option<String> {
    Store::open_reader(&database_path(root)).unwrap().metadata(INDEXED_AT_COMMIT_KEY).unwrap()
}

#[test]
fn zit_watch_kind_in_gate_table() {
    let cases = [
        ("unset-flat", None, "flat", WatchKind::Filesystem),
        ("unset-committed", None, "committed", WatchKind::Vcs),
        ("unset-unborn", None, "unborn", WatchKind::Vcs),
        ("filesystem-committed", Some("filesystem"), "committed", WatchKind::Filesystem),
        ("vcs-committed", Some("vcs"), "committed", WatchKind::Vcs),
        ("vcs-flat", Some("vcs"), "flat", WatchKind::Filesystem),
        ("unknown-committed", Some("sometimes"), "committed", WatchKind::Vcs),
    ];
    let mut failed = Vec::new();
    for (name, value, kind, expected) in cases {
        if std::panic::catch_unwind(|| {
            let tree = temp_tree(name);
            let root = tree.root.join("repo");
            repo(&root, kind);
            index(&root);
            let service = Service::start(&tree.root.join("state"), value, false);
            assert_eq!(service.service.watch_kind_in(&root, None), None);
            service.hold(&root);
            assert_eq!(service.service.watch_kind_in(&root, None), Some(expected));
        }).is_err() {
            eprintln!("FAIL: {name}");
            failed.push(name);
        } else {
            eprintln!("PASS: {name}");
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn zit_lineage_watch_starts_for_every_folder_with_a_lineage() {
    let cases = [
        ("filesystem-committed", Some("filesystem"), "committed", false, true),
        ("vcs-committed", Some("vcs"), "committed", false, true),
        ("unset-unborn", None, "unborn", false, true),
        ("no-watch-committed", Some("vcs"), "committed", true, false),
        ("unset-flat", None, "flat", false, false),
    ];
    let mut failed = Vec::new();
    for (name, value, kind, no_watch, expected) in cases {
        if std::panic::catch_unwind(|| {
            let tree = temp_tree(name);
            let root = tree.root.join("repo");
            repo(&root, kind);
            index(&root);
            let service = Service::start(&tree.root.join("state"), value, no_watch);
            service.hold(&root);
            let lines = service.log.lock().unwrap();
            assert_eq!(lines.iter().any(|line| line.starts_with("Lineage watch active for ")), expected, "{lines:?}");
        }).is_err() {
            eprintln!("FAIL: {name}");
            failed.push(name);
        } else {
            eprintln!("PASS: {name}");
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn zit_unknown_watch_value_is_logged_once_per_service() {
    let tree = temp_tree("watch-unknown-once");
    let service = Service::start(&tree.root.join("state"), Some("sometimes"), false);
    for name in ["first", "second"] {
        let root = tree.root.join(name);
        repo(&root, "committed");
        index(&root);
        service.hold(&root);
        assert_eq!(service.service.watch_kind_in(&root, None), Some(WatchKind::Vcs));
    }
    let lines = service.log.lock().unwrap();
    assert_eq!(lines.iter().filter(|line| line.contains("sometimes")).count(), 1, "{lines:?}");
}

#[test]
fn zit_no_watch_keeps_decided_kind_and_disables_tree_watcher() {
    let tree = temp_tree("watch-disabled");
    let root = tree.root.join("repo");
    repo(&root, "committed");
    index(&root);
    let service = Service::start(&tree.root.join("state"), Some("vcs"), true);
    service.hold(&root);
    assert_eq!(service.service.watch_kind_in(&root, None), Some(WatchKind::Vcs));
    assert!(!service.service.freshness_in(&root, None).unwrap().watching);
}

#[test]
fn zit_vcs_lineage_move_queues_sync_and_records_head() {
    let tree = temp_tree("watch-lineage");
    let root = tree.root.join("repo");
    repo(&root, "committed");
    index(&root);
    let service = Service::start(&tree.root.join("state"), Some("vcs"), false);
    service.hold(&root);
    assert_eq!(service.service.watch_kind_in(&root, None), Some(WatchKind::Vcs));
    assert!(wait_for(|| service.service.freshness_in(&root, None).is_some_and(|f| f.watching)));
    git(&root, &["commit", "--allow-empty", "-q", "-m", "move"]);
    assert!(service.jobs.wait_ended_ok("sync", root.to_str().unwrap()), "{:?}", service.jobs.all());
    assert_eq!(indexed_head(&root), Some(git(&root, &["rev-parse", "HEAD"])));
}

#[test]
fn zit_branch_switch_rearms_the_lineage_watch() {
    let tree = temp_tree("watch-switch-rearm");
    let root = tree.root.join("repo");
    repo(&root, "committed");
    index(&root);
    let service = Service::start(&tree.root.join("state"), Some("vcs"), false);
    service.hold(&root);
    assert!(wait_for(|| service.service.freshness_in(&root, None).is_some_and(|f| f.watching)));
    let active = format!("Lineage watch active for {}", root.display());
    assert!(wait_for(|| service.log.lock().unwrap().iter().filter(|line| line.starts_with(&active)).count() == 1));
    git(&root, &["switch", "-q", "-c", "other"]);
    assert!(wait_for(|| service.log.lock().unwrap().iter().filter(|line| line.starts_with(&active)).count() == 2), "{:?}", service.log.lock().unwrap());
    let mark = service.jobs.all().len();
    git(&root, &["commit", "--allow-empty", "-q", "-m", "move on other"]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    let end = format!(" job end sync {} ok", root.display());
    assert!(wait_for(|| service.jobs.all()[mark..].iter().any(|line| line.ends_with(&end))
        && indexed_head(&root).as_deref() == Some(head.as_str())), "{:?}", service.jobs.all());
    assert!(service.jobs.wait_ended_ok("sync", root.to_str().unwrap()));
    assert_eq!(indexed_head(&root), Some(head));
}

#[test]
fn zit_check_freshness_in_follows_a_watched_head_move() {
    let tree = temp_tree("watch-check-freshness-move");
    let root = tree.root.join("repo");
    let state = tree.root.join("state");
    repo(&root, "committed");
    let guard = TestClient::start(client_options(&state, LIMIT));
    let client = guard.client.as_ref().unwrap();
    let root_str = root.to_str().unwrap();
    assert!(matches!(client.init_in(root_str, None).unwrap(), InitAnswer::Built { .. }));
    assert_eq!(client.ensure_in(root_str, None, None), EnsureOutcome::Ready { root: root_str.into() });
    client.caught_up_in(root_str, None);
    assert!(wait_for(|| client.freshness_in(root_str, None).is_some_and(|f| f.watching)));
    assert_eq!(client.check_freshness_in(root_str, None).unwrap(), FreshnessCheck::Current);
    git(&root, &["commit", "--allow-empty", "-q", "-m", "move"]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert!(wait_for(|| job_ended_ok(&state, "sync", root_str) && indexed_head(&root).as_deref() == Some(head.as_str())), "{:?}", builder_log(&state));
    assert_eq!(client.check_freshness_in(root_str, None).unwrap(), FreshnessCheck::Current);
}

#[test]
fn zit_check_freshness_in_queues_sync_for_moved_head() {
    let tree = temp_tree("watch-check-freshness");
    let root = tree.root.join("repo");
    let state = tree.root.join("state");
    repo(&root, "committed");
    let mut options = client_options(&state, LIMIT);
    options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    let guard = TestClient::start(options);
    let client = guard.client.as_ref().unwrap();
    let root_str = root.to_str().unwrap();
    assert!(matches!(client.init_in(root_str, None).unwrap(), InitAnswer::Built { .. }));
    assert_eq!(client.ensure_in(root_str, None, None), EnsureOutcome::Ready { root: root_str.into() });
    client.caught_up_in(root_str, None);
    assert!(wait_for(|| client.freshness_in(root_str, None).is_some()));
    assert_eq!(client.check_freshness_in(root_str, None).unwrap(), FreshnessCheck::Current);
    git(&root, &["commit", "--allow-empty", "-q", "-m", "move"]);
    assert_eq!(client.check_freshness_in(root_str, None).unwrap(), FreshnessCheck::SyncQueued);
    assert!(wait_for(|| job_ended_ok(&state, "sync", root_str)), "{:?}", builder_log(&state));
    assert_eq!(client.check_freshness_in(root_str, None).unwrap(), FreshnessCheck::Current);
    assert_eq!(indexed_head(&root), Some(git(&root, &["rev-parse", "HEAD"])));
}
