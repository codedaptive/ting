// codechi:test zit
#![cfg(unix)]

use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ::server_core::projects::OpenProjects;
use ::server_host::builder::{BuilderOnDemand, ProjectBuilder, ProjectEnsureOutcome};
use ::server_host::daemon::{Daemon, ServerPaths};
use ::server_host::engine::Engine;
use ::store::{location::database_path, Store};
use serde_json::{json, Value};

use super::fixture::{git, init_repo, TempDir};

#[test]
#[ignore]
fn builder_child() {
    let state = std::env::var_os("TEST_SYNC_BUILDER_STATE").unwrap();
    let gate = std::env::var_os("CCTING_BUILDER_PROCESS_TEST_COLD_BUILD_GATE").unwrap();
    let mut options = ::builder_process::BuilderProcessOptions::new(Path::new(&state));
    let log = options.service.job_log.clone();
    options.service.job_log = Arc::new(move |line| {
        log(line);
        while line.contains(" job start cold-build ") && !Path::new(&gate).is_file() {
            std::thread::sleep(Duration::from_millis(25));
        }
    });
    std::process::exit(::builder_process::run_builder(std::io::stdin(), std::io::stdout(), options));
}

struct Fixture {
    tree: TempDir,
    root: PathBuf,
    other: PathBuf,
    state: PathBuf,
    gate: PathBuf,
    builder: Arc<BuilderOnDemand>,
    daemon: Daemon,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let tree = TempDir::new(name);
        let root = init_repo(&tree.path.join("root"));
        let other = init_repo(&tree.path.join("other"));
        let state = tree.path.join("state");
        let gate = tree.path.join("release");
        std::fs::write(root.join(".git/info/exclude"), format!("{}/\n", ::store::location::DEFAULT_INDEX_DIR)).unwrap();
        let store = Store::open_writer(&database_path(&root)).unwrap();
        let vcs = ::repo_state::GitVcs::default();
        let options = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
        assert!(::index::index_repo(&root, &store, &options, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
        store.close().unwrap();
        let launcher = tree.path.join("builder");
        std::fs::write(&launcher, format!(
            "#!/bin/sh\nexport TEST_SYNC_BUILDER_STATE='{}'\nexport CCTING_BUILDER_PROCESS_TEST_COLD_BUILD_GATE='{}'\nexport CCTING_NO_WATCH=1\nexec '{}' --exact never_queue_sync::builder_child --ignored --nocapture -q --test-threads=1\n",
            state.display(), gate.display(), std::env::current_exe().unwrap().display()
        )).unwrap();
        std::fs::set_permissions(&launcher, std::fs::Permissions::from_mode(0o755)).unwrap();
        let builder = Arc::new(BuilderOnDemand::new(&launcher, &state));
        assert_eq!(builder.ensure(&root, &root), ProjectEnsureOutcome::Ready { root: root.clone() });
        wait_for(|| log(&state).contains(&format!(" job end catch-up {} ok", root.display())));
        let projects = OpenProjects::new(Arc::new(::tool_support::project::open_indexed_project), None);
        let engine = Engine::new(::cli::registry::tool_registry(), projects).with_builder(builder.clone());
        let daemon = Daemon::start(&ServerPaths::for_state_dir(&state).unwrap(), engine, "test", None).unwrap();
        Self { tree, root, other, state, gate, builder, daemon }
    }

    fn hold_other(&self) {
        assert!(matches!(self.builder.ensure(&self.other, &self.other), ProjectEnsureOutcome::Building { .. }));
        wait_for(|| log(&self.state).contains(&format!(" job start cold-build {}", self.other.display())));
    }

    fn sync(&self, root: &Path) -> Value {
        let mut writer = UnixStream::connect(&self.daemon.socket_path).unwrap();
        writer.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        let mut reader = BufReader::new(writer.try_clone().unwrap());
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        writeln!(writer, "{}", json!({"ccting_client": 1, "pid": std::process::id(), "control": 1})).unwrap();
        writeln!(writer, "{}", json!({"jsonrpc":"2.0", "id":1, "method":"ccting/indexWrite", "params":{"op":"sync", "root":root}})).unwrap();
        line.clear();
        reader.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }

    fn assert_queued(&self, root: &Path, reply: &Value) {
        if reply["result"]["result"]["building"] != true {
            wait_for(|| log(&self.state).contains(&format!(" job start sync {}", root.display())));
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::write(&self.gate, "");
        self.daemon.stop();
        self.builder.stop();
        let _ = &self.tree;
    }
}

fn log(state: &Path) -> String {
    std::fs::read_to_string(state.join("builder.log")).unwrap_or_default()
}

fn wait_for(f: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(60);
    while !f() {
        assert!(Instant::now() < deadline, "builder did not reach expected state");
        std::thread::sleep(Duration::from_millis(25));
    }
}

fn record_ignored_tsconfig(f: &Fixture, contents: &str) {
    std::fs::write(
        f.root.join(".git/info/exclude"),
        format!("{}/\ntsconfig.json\n", ::store::location::DEFAULT_INDEX_DIR),
    )
    .unwrap();
    std::fs::write(f.root.join("tsconfig.json"), contents).unwrap();
    f.builder.sync(&f.root).unwrap().unwrap();
}

#[test]
fn zit_sync_queues_for_own_layer_folder() {
    let f = Fixture::new("sync-own-layer-folder");
    let worktree = f.tree.path.join("worktree");
    git(&f.root, &["branch", "-M", "main"]);
    git(&f.root, &["config", "ccvcslib.trunk", "main"]);
    git(&f.root, &["worktree", "add", "-q", "-b", "zone", worktree.to_str().unwrap(), "main"]);
    git(&f.root, &["config", "branch.zone.ccvcslibparent", "main"]);
    let worktree = std::fs::canonicalize(worktree).unwrap();
    let store = Store::open_writer(&database_path(&worktree)).unwrap();
    let vcs = ::repo_state::GitVcs::default();
    let options = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
    assert!(::index::index_repo(&worktree, &store, &options, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    f.hold_other();
    let reply = f.sync(&worktree);
    f.assert_queued(&worktree, &reply);
}

#[test]
fn zit_unchanged_sync_avoids_builder_while_other_build_is_held() {
    let f = Fixture::new("sync-noop-held-other");
    f.hold_other();
    let before = log(&f.state);
    let reply = f.sync(&f.root);
    assert_eq!(reply["result"]["routed"], true, "{reply}");
    assert_eq!(reply["result"]["result"]["filesChanged"], 0, "{reply}");
    let after = log(&f.state);
    assert!(!after[before.len()..].contains(&format!(" job start sync {}", f.root.display())), "{after}");
    assert!(!after.contains(&format!(" job end cold-build {}", f.other.display())), "{after}");
}

#[test]
fn zit_sync_queues_when_ignored_tsconfig_changes() {
    let f = Fixture::new("sync-ignored-tsconfig");
    record_ignored_tsconfig(
        &f,
        r#"{"compilerOptions":{"baseUrl":".","paths":{"@app/*":["src/app/*"]}}}"#,
    );
    f.hold_other();
    let before = log(&f.state);
    let reply = f.sync(&f.root);
    assert_eq!(reply["result"]["routed"], true, "{reply}");
    assert_eq!(reply["result"]["result"]["filesChanged"], 0, "{reply}");
    let after = log(&f.state);
    assert!(!after[before.len()..].contains(&format!(" job start sync {}", f.root.display())), "{after}");
    assert!(!after.contains(&format!(" job end cold-build {}", f.other.display())), "{after}");
    std::fs::write(
        f.root.join("tsconfig.json"),
        r#"{"compilerOptions":{"baseUrl":".","paths":{"@app/*":["src/changed/*"]}}}"#,
    )
    .unwrap();
    let reply = f.sync(&f.root);
    f.assert_queued(&f.root, &reply);
}

#[test]
fn zit_sync_queues_when_extends_target_outside_folder_changes() {
    let f = Fixture::new("sync-ignored-tsconfig-outside-extends");
    std::fs::create_dir_all(f.tree.path.join("shared")).unwrap();
    std::fs::write(
        f.tree.path.join("shared/tsconfig.base.json"),
        r#"{"compilerOptions":{"baseUrl":".","paths":{"@shared/*":["src/shared/*"]}}}"#,
    )
    .unwrap();
    record_ignored_tsconfig(
        &f,
        r#"{"extends":"../shared/tsconfig.base.json","compilerOptions":{"baseUrl":".","paths":{"@app/*":["src/app/*"]}}}"#,
    );
    f.hold_other();
    let before = log(&f.state);
    let reply = f.sync(&f.root);
    assert_eq!(reply["result"]["routed"], true, "{reply}");
    assert_eq!(reply["result"]["result"]["filesChanged"], 0, "{reply}");
    let after = log(&f.state);
    assert!(!after[before.len()..].contains(&format!(" job start sync {}", f.root.display())), "{after}");
    assert!(!after.contains(&format!(" job end cold-build {}", f.other.display())), "{after}");
    std::fs::write(
        f.tree.path.join("shared/tsconfig.base.json"),
        r#"{"compilerOptions":{"baseUrl":".","paths":{"@shared/*":["src/changed/*"]}}}"#,
    )
    .unwrap();
    let reply = f.sync(&f.root);
    f.assert_queued(&f.root, &reply);
}

#[test]
fn zit_sync_queues_without_module_config_record() {
    let f = Fixture::new("sync-no-module-config-record");
    let store = Store::open_writer(&database_path(&f.root)).unwrap();
    store
        .finish_index_job_removing(
            &::store::StoreBatch::default(),
            &[],
            &[::resolve_base::module_config::MODULE_CONFIG_METADATA_KEY],
            1,
        )
        .unwrap();
    store.close().unwrap();
    f.hold_other();
    let reply = f.sync(&f.root);
    f.assert_queued(&f.root, &reply);
}

#[test]
#[ignore]
fn deadline_child() {
    let f = Fixture::new("sync-deadline");
    f.hold_other();
    let reply = f.sync(&f.root);
    f.assert_queued(&f.root, &reply);
}

#[test]
fn zit_sync_queues_when_changes_read_exceeds_bound() {
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "never_queue_sync::deadline_child", "--ignored", "--nocapture"])
        .env("CCTING_STATUS_DEADLINE_MS", "0")
        .output().unwrap();
    assert!(output.status.success(), "stdout: {}\nstderr: {}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
}

#[test]
fn zit_sync_queues_while_root_job_is_running() {
    let f = Fixture::new("sync-root-running");
    let builder = f.builder.clone();
    let root = f.root.clone();
    let job = std::thread::spawn(move || builder.index(&root, None, false));
    wait_for(|| log(&f.state).contains(&format!(" job start cold-build {}", f.root.display())));
    let reply = f.sync(&f.root);
    assert_eq!(reply["result"]["result"]["building"], true, "{reply}");
    std::fs::write(&f.gate, "").unwrap();
    job.join().unwrap();
}

#[test]
fn zit_sync_queues_for_incomplete_index() {
    let f = Fixture::new("sync-incomplete");
    f.hold_other();
    let store = Store::open_writer(&database_path(&f.root)).unwrap();
    store.begin_index_job(1).unwrap();
    store.close().unwrap();
    let reply = f.sync(&f.root);
    f.assert_queued(&f.root, &reply);
}

#[test]
fn zit_sync_queues_for_edited_tracked_file() {
    let f = Fixture::new("sync-edited");
    f.hold_other();
    std::fs::write(f.root.join("src/app/main.ts"), "export const x = 2;\n").unwrap();
    let reply = f.sync(&f.root);
    f.assert_queued(&f.root, &reply);
}

#[test]
fn zit_sync_queues_when_exclude_scope_changes() {
    let f = Fixture::new("sync-exclude-scope");
    f.hold_other();
    std::fs::write(f.root.join(".git/info/exclude"), format!("{}/\nignored/\n", ::store::location::DEFAULT_INDEX_DIR)).unwrap();
    let reply = f.sync(&f.root);
    f.assert_queued(&f.root, &reply);
}

#[test]
fn zit_sync_queues_when_head_moves_without_file_changes() {
    let f = Fixture::new("sync-empty-commit");
    f.hold_other();
    git(&f.root, &["commit", "--allow-empty", "-q", "-m", "empty"]);
    let reply = f.sync(&f.root);
    f.assert_queued(&f.root, &reply);
}
