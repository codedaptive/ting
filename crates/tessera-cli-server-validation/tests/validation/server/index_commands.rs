//! Pinned fork init/index path, schema-less repair, and maintenance command contracts.

#[cfg(unix)]
mod lifetime;
mod init;
use init::*;
mod maintenance;
use maintenance::*;
mod recovery;
use recovery::*;
mod rebuild;
use rebuild::*;

use crate::process_slot::process_slot;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use ::shared::PROGRAM_NAME;
use ::shared::UNATTENDED_PROGRAM_NAME;
use graph_data::DEFAULT_INDEX_DIR;
use ::store_location::{database_path, DATABASE_FILENAME};
use ::store_handle::Store;

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Project(PathBuf, std::time::SystemTime);
impl Project {
    fn new() -> Self {
        let raw = std::env::temp_dir().join(format!("ccting-cli-index-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&raw).unwrap();
        Self(std::fs::canonicalize(raw).unwrap(), std::time::SystemTime::now())
    }
    fn source(&self, name: &str) { std::fs::write(self.0.join("a.py"), format!("def {name}():\n    return 1\n")).unwrap(); }
    fn run(&self, args: &[&str]) -> (i32, String) { run(&self.0, &self.0.join("state"), args) }
    fn init(&self) { self.init_env(&[]); }
    fn init_env(&self, env: &[(&str, &str)]) {
        self.source("alpha"); let r = run_env(&self.0, &self.0.join("state"), env, &["init", "--yes"]);
        assert_eq!(r.0, 0, "{}", r.1);
        assert!(r.1.contains("Initialized in"), "{}", r.1);
    }
    fn names(&self) -> Vec<String> { names_at(&database_path(&self.0)) }
}
impl Drop for Project {
    fn drop(&mut self) {
        crate::process::stop(&self.0.join("state"), self.1);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
/// The `a.py` names the store at `db` holds, read from that exact file.
fn names_at(db: &Path) -> Vec<String> {
    let store = Store::open_reader(db).unwrap();
    let names = store.nodes_by_file("a.py").unwrap().into_iter().map(|n| n.name).collect();
    store.close().unwrap(); names
}
fn run(cwd: &Path, state: &Path, args: &[&str]) -> (i32, String) {
    run_env(cwd, state, &[], args)
}
fn run_env(cwd: &Path, state: &Path, env: &[(&str, &str)], args: &[&str]) -> (i32, String) {
    let r = run_output(cwd, state, env, args);
    (r.status.code().unwrap_or(-1), format!("{}{}", String::from_utf8_lossy(&r.stdout), String::from_utf8_lossy(&r.stderr)))
}
fn run_output(cwd: &Path, state: &Path, env: &[(&str, &str)], args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_ccting-accept")).args(args).current_dir(cwd)
        .stdin(Stdio::null()).env("CCTING_STATE_DIR", state).env_remove("CCTING_NO_DAEMON")
        .env("CCTING_NO_WATCHDOG", "1").env("CCTING_PPID_POLL_MS", "0")
        .env("CCTING_NO_WATCH", "0").env("NO_COLOR", "1")
        .env_remove("CCTING_DIR")
        .envs(env.iter().copied()).output().unwrap()
}

fn color_output(p: &Project, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_ccting-accept")).args(args).current_dir(&p.0)
        .stdin(Stdio::null()).env("CCTING_STATE_DIR", p.0.join("state"))
        .env_remove("CCTING_NO_DAEMON").env("CCTING_UNICODE", "1").env_remove("CCTING_ASCII")
        .env_remove("CCTING_DIR").env_remove("CI").env_remove("FORCE_COLOR").env_remove("NO_COLOR")
        .output().unwrap()
}

#[test]
fn index_lifecycle_and_guidance() {
    check_cases![
        validation_ansi_uninit_warning_and_no_color_override,
        validation_ansi_index_error_and_default_pipe,
        validation_ansi_daemon_info_and_no_color_override,
        validation_init_with_closed_stdin_builds_by_default_and_legacy_index_is_ignored,
        validation_explicit_uninitialized_index_path_never_rebuilds_its_initialized_parent,
        validation_explicit_initialized_and_bare_index_rebuild_the_selected_project,
        validation_schema_less_ancestor_never_hijacks_cli_guidance_and_init_repairs_empty_file,
        validation_init_refuses_foreign_file_without_modifying_it_and_refuses_filesystem_root,
        validation_sync_updates_ancestor_and_uninit_cancels_or_removes_it,
        validation_a_tableless_sqlite_file_is_repaired_by_init_without_an_already_initialized_message,
        validation_init_offers_disabled_watch_hooks_on_both_paths_and_uninit_removes_only_its_blocks,
        validation_init_help_documents_yes_and_legacy_index,
        super::status_json::validation_status_json_reports_the_real_index_facts,
    ];
}

#[test]
fn sync_recovery_and_rebuild_targets() {
    check_cases![
        #[cfg(unix)] validation_recovery_cli_sync_prints_the_summary_of_an_edit,
        #[cfg(unix)] validation_recovery_cli_sync_refuses_a_live_foreign_writer_through_a_started_server,
        #[cfg(unix)] resolution_failure,
        #[cfg(unix)] validation_recovery_cli_sync_refuses_a_live_writer_in_the_owner_data_directory,
        validation_selected_target_rebuild_from_a_child_writes_the_custom_target,
        #[cfg(unix)] validation_selected_target_rebuild_then_sync_reuses_the_database_file,
    ];
}
