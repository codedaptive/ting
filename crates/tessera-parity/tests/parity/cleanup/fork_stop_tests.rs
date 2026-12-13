//! `tool/fork.sh stop` against a fake fork whose server and builder are real local processes. The stop must end the
//! run-owned server and builder itself: a `daemon --stop` that answers success stops nothing, so a stop is proven only
//! when both are seen gone. A process a pid file names but the run does not own is left running.
//! Live-pid stops use a test-only ps cap through --test-clock; snapshot_diagnostics_tests.rs pins production limits.
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::test_dir::TestDir;

use super::{
    install_fake_fork, is_alive, run_sh, spawn_detached, spawn_detached_reaped, wait_until, Reaper,
};

/// The fork adapter, as the harness runs it.
pub(super) fn adapter() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/tool/tool.sh")
}

/// Allow real ps calls and stand-ins time to spawn under load without changing the production cap.
pub(super) const TEST_PS_CAP_MS: u64 = 10000;

/// Absolute path to a stop test-clock module shared by process-stop and snapshot-diagnostics tests.
pub(super) fn clock(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/parity/cleanup/fixtures")
        .join(name)
}

/// Stop arguments with the stall-tolerant clock and test-only ps cap for live-pid identity lookups.
pub(super) fn test_clock_stop_args() -> [String; 4] {
    [
        "fork".to_string(),
        "stop".to_string(),
        "--test-clock".to_string(),
        clock("snapshot_diag_clock.mjs").display().to_string(),
    ]
}

/// A fake fork with its state and home folders under `root`, and the environment a fork adapter runs in.
pub(super) fn fork_setup(root: &Path) -> (PathBuf, PathBuf, Vec<(String, String)>) {
    let fork = root.join("fork");
    let state = root.join("state");
    let home = root.join("home");
    install_fake_fork(&fork);
    fs::create_dir_all(&state).unwrap();
    fs::create_dir_all(&home).unwrap();
    let env = vec![
        (
            "PATH".to_string(),
            std::env::var("PATH").unwrap_or_default(),
        ),
        (
            "TMPDIR".to_string(),
            std::env::temp_dir().display().to_string(),
        ),
        ("PARITY_FORK".to_string(), fork.display().to_string()),
        ("PARITY_STATE".to_string(), state.display().to_string()),
        ("PARITY_HOME".to_string(), home.display().to_string()),
    ];
    (fork, state, env)
}

/// Starts one fake fork process under `role` (`respond` exits on TERM, `ignore` does not) and returns its pid.
pub(super) fn start(
    root: &Path,
    fork: &Path,
    state: &Path,
    role: &str,
    mode: &str,
    env: &[(String, String)],
) -> u32 {
    let bin = fork.join("dist/bin/codegraph.js").display().to_string();
    let state = state.display().to_string();
    spawn_detached(
        root,
        &["node", bin.as_str(), "hold", role, state.as_str(), mode],
        env,
    )
}

/// Opts successful-stop stand-ins in to exit reaping to narrow the zombie window seen by the adapter.
fn start_reaped(
    root: &Path,
    fork: &Path,
    state: &Path,
    role: &str,
    mode: &str,
    env: &[(String, String)],
) -> u32 {
    let bin = fork.join("dist/bin/codegraph.js").display().to_string();
    let state = state.display().to_string();
    spawn_detached_reaped(
        root,
        &["node", bin.as_str(), "hold", role, state.as_str(), mode],
        env,
    )
}

/// Whether the fake process under `role` has written its pid file.
pub(super) fn started(state: &Path, role: &str) -> bool {
    wait_until(10, || state.join(format!("{role}.pid")).exists())
}

/// Writes a pid file under `role` that names `pid`, as the fork writes one.
fn write_pid_file(state: &Path, role: &str, pid: u32) {
    fs::write(
        state.join(format!("{role}.pid")),
        format!("{{\"pid\": {pid}}}\n"),
    )
    .unwrap();
}

fn server_and_builder_are_stopped(mode: &str) {
    let root = TestDir::new(&format!("cleanup-fork-{mode}"));
    let (fork, state, env) = fork_setup(&root.path);
    let server = start_reaped(&root.path, &fork, &state, "server", mode, &env);
    let builder = start_reaped(&root.path, &fork, &state, "builder", mode, &env);
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    assert!(
        started(&state, "server") && started(&state, "builder"),
        "the fake fork did not start"
    );
    let stop = run_sh(&adapter(), &test_clock_stop_args().each_ref().map(String::as_str), &env);
    assert_eq!(stop.code, 0, "fork.sh stop failed: {}", stop.stderr);
    assert!(
        !is_alive(server),
        "the run-owned server (pid {server}) still runs after stop"
    );
    assert!(
        !is_alive(builder),
        "the run-owned builder (pid {builder}) still runs after stop"
    );
}

// slow: the first two ps calls sleep 3 s each; teardown may reach the 60 s fixture hang guard.
#[test]
fn cleanup_fork_stop_slow_ps_ends_server_and_builder() {
    let root = TestDir::new("cleanup-fork-slow-ps");
    let (fork, state, mut env) = fork_setup(&root.path);
    let bin = root.path.join("bin");
    fs::create_dir(&bin).unwrap();
    let ps = bin.join("ps");
    fs::write(
        &ps,
        "#!/bin/sh\necho call >> \"$PS_LOG\"\ncount=0\n[ ! -f \"$PS_COUNT\" ] || count=$(cat \"$PS_COUNT\")\ncount=$((count + 1))\necho \"$count\" > \"$PS_COUNT\"\n[ \"$count\" -gt 2 ] || sleep 3\nexec /bin/ps \"$@\"\n",
    )
    .unwrap();
    fs::set_permissions(&ps, fs::Permissions::from_mode(0o755)).unwrap();
    super::set_var(
        &mut env,
        "PATH",
        &format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default()),
    );
    super::set_var(&mut env, "PS_LOG", &root.path.join("ps.log").display().to_string());
    super::set_var(&mut env, "PS_COUNT", &root.path.join("ps.count").display().to_string());
    let server = start_reaped(&root.path, &fork, &state, "server", "respond", &env);
    let builder = start_reaped(&root.path, &fork, &state, "builder", "respond", &env);
    let _reaped = Reaper { root: root.path.clone() };
    assert!(started(&state, "server") && started(&state, "builder"), "the fake fork did not start");
    let stop = run_sh(&adapter(), &test_clock_stop_args().each_ref().map(String::as_str), &env);
    assert_eq!(stop.code, 0, "fork.sh stop failed: {}", stop.stderr);
    assert!(!is_alive(server), "the run-owned server (pid {server}) still runs after stop");
    assert!(!is_alive(builder), "the run-owned builder (pid {builder}) still runs after stop");
    assert!(fs::read_to_string(root.path.join("ps.log")).unwrap().lines().count() >= 2);
}

fn cleanup_fork_stop_ends_a_server_and_a_builder_that_respond_to_term() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    server_and_builder_are_stopped("respond");
}

// slow: TERM-ignoring processes require KILL escalation after the grace windows, which run on the test clock.
fn cleanup_fork_stop_escalates_past_a_server_and_a_builder_that_ignore_term() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    server_and_builder_are_stopped("ignore");
}

fn unrelated_process_survives(role: &str) {
    let root = TestDir::new(&format!("cleanup-fork-unrelated-{role}"));
    let (_fork, state, env) = fork_setup(&root.path);
    let unrelated = spawn_detached(&root.path, &["sleep", "300"], &env);
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    write_pid_file(&state, role, unrelated);
    let stop = run_sh(&adapter(), &test_clock_stop_args().each_ref().map(String::as_str), &env);
    assert_eq!(stop.code, 0, "fork.sh stop failed: {}", stop.stderr);
    let stopped = wait_until(1, || !is_alive(unrelated));
    assert!(
        !stopped,
        "an unrelated process (pid {unrelated}) named by the {role} pid file was stopped"
    );
}

fn cleanup_fork_stop_leaves_an_unrelated_process_named_by_the_builder_pid_alone() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    unrelated_process_survives("builder");
}

fn cleanup_fork_stop_leaves_an_unrelated_process_named_by_the_server_pid_alone() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    unrelated_process_survives("server");
}

fn cleanup_fork_stop_observes_the_real_server_and_builder_launch_shapes() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("cleanup-fork-real-shapes");
    let (fork, state, mut env) = fork_setup(&root.path);
    env.push((
        "CODEGRAPH_STATE_DIR".to_string(),
        state.display().to_string(),
    ));
    env.push((
        "HOME".to_string(),
        root.path.join("home").display().to_string(),
    ));
    let builder_entry = fork.join("dist/extensions/host/builder/main.js");
    fs::create_dir_all(builder_entry.parent().unwrap()).unwrap();
    fs::copy(fork.join("dist/bin/codegraph.js"), &builder_entry).unwrap();
    let cli = fork.join("dist/bin/codegraph.js").display().to_string();
    let builder_entry = builder_entry.display().to_string();
    let server = spawn_detached_reaped(&root.path, &["node", &cli, "serve", "--mcp"], &env);
    let builder = spawn_detached_reaped(&root.path, &["node", &builder_entry], &env);
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    assert!(
        started(&state, "server") && started(&state, "builder"),
        "the launch-shape fixtures did not start"
    );
    let stop = run_sh(&adapter(), &test_clock_stop_args().each_ref().map(String::as_str), &env);
    assert_eq!(stop.code, 0, "fork.sh stop failed: {}", stop.stderr);
    assert!(!is_alive(server), "the real-shape server survives stop");
    assert!(!is_alive(builder), "the real-shape builder survives stop");
}

fn cleanup_fork_stop_does_not_adopt_another_run_using_the_same_fork() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("cleanup-fork-other-run");
    let (fork, state, env) = fork_setup(&root.path);
    let other_state = root.path.join("other-state");
    fs::create_dir(&other_state).unwrap();
    let mut other_env = env.clone();
    super::set_var(
        &mut other_env,
        "PARITY_STATE",
        &other_state.display().to_string(),
    );
    let other = start(
        &root.path,
        &fork,
        &other_state,
        "builder",
        "respond",
        &other_env,
    );
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    assert!(
        started(&other_state, "builder"),
        "the other run did not start"
    );
    write_pid_file(&state, "builder", other);
    let stop = run_sh(&adapter(), &test_clock_stop_args().each_ref().map(String::as_str), &env);
    assert_eq!(
        stop.code, 0,
        "a positively foreign process should not prevent stop: {}",
        stop.stderr
    );
    assert!(
        is_alive(other),
        "a shared fork path adopted the other run's builder"
    );
}

fn cleanup_fork_stop_rejects_an_unknown_node_identity_without_signalling_it() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("cleanup-fork-unknown");
    let (fork, state, env) = fork_setup(&root.path);
    let other_state = root.path.join("unknown-state");
    fs::create_dir(&other_state).unwrap();
    // The inherited state says this run, but the actual role command names another state.
    let unknown = start(&root.path, &fork, &other_state, "builder", "respond", &env);
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    assert!(
        started(&other_state, "builder"),
        "the unknown process did not start"
    );
    write_pid_file(&state, "builder", unknown);
    let stop = run_sh(&adapter(), &test_clock_stop_args().each_ref().map(String::as_str), &env);
    assert_ne!(stop.code, 0, "an unknown identity was reported stopped");
    assert!(stop.stderr.split_whitespace().any(|field| field == "kind=generic"), "expected an identity rejection: {}", stop.stderr);
    assert!(is_alive(unknown), "an unknown identity was signalled");
}

fn cleanup_fork_stop_accepts_pid_files_naming_processes_already_gone() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("cleanup-fork-stale");
    let (_fork, state, env) = fork_setup(&root.path);
    let gone = spawn_detached(&root.path, &["true"], &env);
    assert!(wait_until(5, || !is_alive(gone)), "pid {gone} did not exit");
    write_pid_file(&state, "server", gone);
    write_pid_file(&state, "builder", gone);
    let stop = run_sh(&adapter(), &["fork", "stop"], &env);
    assert_eq!(stop.code, 0, "fork.sh stop failed: {}", stop.stderr);
}

case_table! {
    cleanup_fork_stop_ends_a_server_and_a_builder_that_respond_to_term,
    cleanup_fork_stop_escalates_past_a_server_and_a_builder_that_ignore_term,
    cleanup_fork_stop_leaves_an_unrelated_process_named_by_the_builder_pid_alone,
    cleanup_fork_stop_leaves_an_unrelated_process_named_by_the_server_pid_alone,
    cleanup_fork_stop_observes_the_real_server_and_builder_launch_shapes,
    cleanup_fork_stop_does_not_adopt_another_run_using_the_same_fork,
    cleanup_fork_stop_rejects_an_unknown_node_identity_without_signalling_it,
    cleanup_fork_stop_accepts_pid_files_naming_processes_already_gone,
}
