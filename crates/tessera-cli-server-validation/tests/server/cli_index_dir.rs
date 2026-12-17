//! CLI requests select their own index folder; MCP sessions keep the machine server's folder (rule 39).
#![cfg(unix)]

mod selection;
use selection::*;
mod prompt;
use prompt::*;
mod builder;
use builder::*;

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ::host_lock_index::read_index_identity_at_database;
use ::host_lock_writer::{release_writer_lock_at_path, try_acquire_writer_lock_at_path_in};
use ::host_lock_writer::{WriterAcquire, WRITER_LOCK_FILE};
use ::host_lock_rebuild::REBUILD_LOCK_FILE;
use ::index_project::build_project_index;
use ::index_types::IndexOptions;
use graph_data::DEFAULT_INDEX_DIR;
use ::store_location::database_path;
use serde_json::{json, Value};

use crate::cli_server::Server;
use crate::fixture::{git, init_repo, TempDir};
use crate::process_slot::process_slot;

/// How long `cli_builder_folder_case` polls for the builder's lock or answer before it fails the test. It only stops a
/// builder that never produces the outcome from hanging the run, and it measures no speed.
const HANG_GUARD: Duration = Duration::from_secs(300);

struct Fixture {
    temp: TempDir,
    root: PathBuf,
    locks: Vec<PathBuf>,
}

impl Fixture {
    fn new(custom: bool) -> Self {
        assert!(
            std::env::var_os("CCTING_DIR").is_none(),
            "run with CCTING_DIR unset: the index builds and the server's own data folder are read from it"
        );
        let temp = TempDir::new("cli-index-folder");
        let root = init_repo(&temp.path.join("repo"));
        std::fs::write(root.join(".gitignore"), ".custom/\n").unwrap();
        if custom {
            // Two files only the `.custom` index holds, so its file count (3, with the repository's main.ts)
            // differs from the default folder's index's (2: main.ts and default_only.ts).
            std::fs::write(root.join("custom_only.ts"), "export const customOnly = 1;\n").unwrap();
            std::fs::write(root.join("custom_two.ts"), "export const customTwo = 2;\n").unwrap();
            build(&root);
            std::fs::rename(root.join(DEFAULT_INDEX_DIR), root.join(".custom")).unwrap();
            std::fs::remove_file(root.join("custom_only.ts")).unwrap();
            std::fs::remove_file(root.join("custom_two.ts")).unwrap();
        }
        std::fs::write(root.join("default_only.ts"), "export const defaultOnly = 1;\n").unwrap();
        build(&root);
        let mut locks = Vec::new();
        for folder in if custom { vec![".custom", DEFAULT_INDEX_DIR] } else { vec![DEFAULT_INDEX_DIR] } {
            locks.push(hold(&root, folder, WRITER_LOCK_FILE));
        }
        Self { temp, root, locks }
    }

    fn start(&self) -> Server {
        self.start_with_folder(None)
    }

    fn start_with_folder(&self, folder: Option<&str>) -> Server {
        let server = Server::outside_root();
        // Start the detached server without opening either fixture index.
        let mut command = server.command(&self.temp.path);
        match folder {
            Some(folder) => command.env("CCTING_DIR", folder),
            None => command.env_remove("CCTING_DIR"),
        };
        let output = command.args(["status", "-j"]).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        server
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for lock in &self.locks {
            release_writer_lock_at_path(lock);
        }
    }
}

/// Takes `file` in `root`'s data folder `folder` for this process, stamped with that folder's database identity.
fn hold(root: &Path, folder: &str, file: &str) -> PathBuf {
    let db = root.join(folder).join(database_path(root).file_name().unwrap());
    let lock = db.with_file_name(file);
    let named = (folder != DEFAULT_INDEX_DIR).then_some(folder);
    let held = try_acquire_writer_lock_at_path_in(root, &lock, "test-hold", named, || read_index_identity_at_database(&db));
    assert!(matches!(held, Ok(WriterAcquire::Acquired { .. })), "{held:?}");
    lock
}

fn build(root: &Path) {
    let options = IndexOptions { threads: 1, ..IndexOptions::default() };
    let result = build_project_index(root, &database_path(root), &options, Duration::from_secs(30), &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
}

fn cli(server: &Server, root: &Path, args: &[&str]) -> String {
    cli_with_folder(server, root, args, Some(".custom"))
}

fn cli_with_folder(server: &Server, root: &Path, args: &[&str], folder: Option<&str>) -> String {
    let mut command = server.command(root);
    match folder {
        Some(folder) => command.env("CCTING_DIR", folder),
        None => command.env_remove("CCTING_DIR"),
    };
    let output = command.args(args).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn client_and_builder_index_folders() {
    crate::cases::run(&[
        ("zit_unset_cli_folder_ignores_the_servers_folder", zit_unset_cli_folder_ignores_the_servers_folder),
        ("zit_tool_call_answers_from_cli_folder", zit_tool_call_answers_from_cli_folder),
        ("zit_status_uses_cli_folder", zit_status_uses_cli_folder),
        ("zit_files_uses_cli_folder", zit_files_uses_cli_folder),
        ("zit_status_missing_cli_folder_is_not_initialized", zit_status_missing_cli_folder_is_not_initialized),
        ("zit_mcp_keeps_server_folder_after_cli_override", zit_mcp_keeps_server_folder_after_cli_override),
        ("zit_status_reports_a_rebuild_in_the_cli_folder", zit_status_reports_a_rebuild_in_the_cli_folder),
        ("zit_cli_folder_b1b_seed", zit_cli_folder_b1b_seed),
        ("zit_cli_folder_b1b_quiet_sync_no_daemon_notice", zit_cli_folder_b1b_quiet_sync_no_daemon_notice),
        ("zit_cli_folder_b2_prompt_indexed", || prompt_folder_case(true, true)),
        ("zit_cli_folder_b2_prompt_uninitialized", || prompt_folder_case(false, false)),
        ("zit_cli_folder_b2_prompt_custom_rebuild", || prompt_rebuild_case(".custom", false)),
        ("zit_cli_folder_b2_prompt_default_rebuild", || prompt_rebuild_case(DEFAULT_INDEX_DIR, true)),
        ("zit_cli_folder_b2_nav_custom_rebuild", || nav_rebuild_case(".custom", true)),
        ("zit_cli_folder_b2_nav_default_rebuild", || nav_rebuild_case(DEFAULT_INDEX_DIR, false)),
        ("zit_cli_folder_b1b_ensure", || cli_builder_folder_case("ensure")),
        ("zit_cli_folder_b1b_first_open_sync", || cli_builder_folder_case("first_open_sync")),
        ("zit_cli_folder_b1b_sync", || cli_builder_folder_case("sync")),
        ("zit_cli_folder_b1b_tool_ensure", || cli_builder_folder_case("tool_ensure")),
        ("zit_cli_folder_b1b_tool_fresh_sync", || cli_builder_folder_case("tool_fresh_sync")),
    ]);
}
