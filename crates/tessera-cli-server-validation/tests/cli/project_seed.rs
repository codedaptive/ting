//! `project seed` through the CLI, with real worktrees, builders and machine server.

use crate::process_slot::process_slot;
use crate::repo::Repo;
use ::builder_registry::{registered_project_of, PROJECT_FLAG_SEEDED};
use ::cli_support_server::ServeEnv;
use ::cli_support_terminal::ASCII_GLYPHS;
use ::server_core_projects::projects::OpenProjects;
use project_fake::open_fake_project;
use ::server_core_tools::protocol::ToolRegistry;
use server_host_builder::BuilderOnDemand;
use ::server_builder_api::ProjectBuilder;
use ::server_host_daemon::daemon::Daemon;
use ::ccsrv_daemon::ServerPaths;
use ::server_host_session::engine::Engine;
use ::store_location::{database_path, is_initialized};
use ::store_handle::Store;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn worktrees(tag: &str, indexed: bool) -> (Repo, PathBuf, PathBuf) {
    let repo = Repo::new(tag);
    let source = repo.repo();
    let target = repo.dir.join("target");
    let status = Command::new("git")
        .args(["worktree", "add", "-q", "--detach", "../target"])
        .current_dir(&source)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .status()
        .unwrap();
    assert!(status.success());
    if indexed {
        let store = Store::open_writer(&database_path(&source)).unwrap();
        store.set_metadata("fixture", "value", 1).unwrap();
        store.close().unwrap();
        assert!(is_initialized(&source));
    }
    (repo, source, target)
}

fn seed(target: &Path, state: &Path, program: &Path) -> (i32, String, String) {
    let env = ServeEnv {
        state_dir: Some(state.to_str().unwrap().to_owned()),
        builder_program: Some(program.to_owned()),
        ..ServeEnv::default()
    };
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = ::cli_host_project::project_command(
        &["seed".into(), target.to_str().unwrap().into()],
        target,
        &env,
        &ASCII_GLYPHS,
        &mut out,
        &mut err,
    );
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

fn assert_seeded(state: &Path, target: &Path) {
    assert!(is_initialized(target));
    let record = registered_project_of(state, target).unwrap();
    assert_ne!(record.flags & PROJECT_FLAG_SEEDED, 0);
}

pub(crate) fn zit_seeds_a_worktree_from_its_indexed_sibling() {
    let _slot = process_slot(false);
    let (repo, _source, target) = worktrees("project-seed-indexed", true);
    let state = repo.dir.join("state");
    let _state_guard = crate::process::State::new(&state);
    let (code, out, err) = seed(&target, &state, Path::new(env!("CARGO_BIN_EXE_ccting-accept")));
    assert_eq!(code, 0, "stdout: {out}; stderr: {err}");
    assert_seeded(&state, &target);
    assert!(out.lines().any(|line| line == format!("[OK] Seeded {}", target.display())), "{out}");
}

pub(crate) fn zit_a_worktree_with_no_indexed_sibling_exits_3() {
    let _slot = process_slot(false);
    let (repo, _source, target) = worktrees("project-seed-no-sibling", false);
    let state = repo.dir.join("state");
    let _state_guard = crate::process::State::new(&state);
    let (code, out, err) = seed(&target, &state, Path::new(env!("CARGO_BIN_EXE_ccting-accept")));
    assert_eq!(code, 3, "stdout: {out}; stderr: {err}");
    assert!(out.lines().any(|line| line == format!("[i] Could not seed {}: no sibling worktree has an index", target.display())), "{out}");
    assert!(!is_initialized(&target));
}

pub(crate) fn zit_a_seed_that_fails_exits_1() {
    let _slot = process_slot(false);
    let (repo, _source, target) = worktrees("project-seed-failed", true);
    let state = repo.dir.join("state");
    let _state_guard = crate::process::State::new(&state);
    let (code, out, err) = seed(&target, &state, &repo.dir.join("missing-builder"));
    assert_eq!(code, 1, "stdout: {out}; stderr: {err}");
    assert!(err.lines().any(|line| line.starts_with(&format!("[ERR] Could not seed {}: ", target.display()))), "{err}");
    assert!(!is_initialized(&target));
}

pub(crate) fn zit_seeds_through_a_running_server() {
    let _slot = process_slot(false);
    let (repo, _source, target) = worktrees("project-seed-server", true);
    let state = repo.dir.join("state");
    std::fs::create_dir_all(&state).unwrap();
    let program = Path::new(env!("CARGO_BIN_EXE_ccting-accept"));
    let _state_guard = crate::process::State::new(&state);
    let builder = Arc::new(BuilderOnDemand::new(program, &state));
    let running = crate::running_builder::RunningBuilder(builder.clone());
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
        .with_builder(builder.clone());
    let paths = ServerPaths::for_state_dir(&::server_host_proxy::daemon::TING, &state).unwrap();
    let daemon = crate::process::RunningDaemon(Daemon::start(&paths, engine, "test", None).unwrap());
    let maintenance = builder.run_maintenance();
    let deadline = Instant::now() + Duration::from_secs(60);
    while !state.join("builder.pid").exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    let builder_running = state.join("builder.pid").exists();
    let result = if builder_running { Some(seed(&target, &state, program)) } else { None };
    drop(daemon);
    drop(running);
    assert!(matches!(maintenance, Some(Ok(_))), "builder maintenance did not start successfully");
    assert!(builder_running, "server builder did not acquire builder.pid");
    let (code, out, err) = result.unwrap();
    assert_eq!(code, 0, "stdout: {out}; stderr: {err}");
    assert_seeded(&state, &target);
    assert!(out.lines().any(|line| line == format!("[OK] Seeded {}", target.display())), "{out}");
}
