//! The navigation commands' harness: the binary run as a user runs it, a project indexed through the binary's
//! `init`, and what the owners answer for the same index (the store's file records, `handle_node`).

use crate::bounded_output::{bounded_output, try_bounded_output, LIMIT};
use serde_json::Value;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use ::shared::test_support::TempDir;
use ::shared::FileRecord;
use ::store::location::database_path;
use ::store::Store;
use ::tool_node::handlers::node::handle_node;
use ::tool_support::project::IndexedProject;

/// The shared fixture's sources: two directories holding a same-named function, a nested directory, a Python file
/// and a capitalised top-level file (byte order puts it first, `localeCompare` last).
pub const FIXTURE_FILES: &[(&str, &str)] = &[
    ("src/util.ts", "export function util(x: number) {\n  return x + 1;\n}\n"),
    ("src/deep/inner.ts", "export function inner(): number {\n  return 2;\n}\n"),
    ("a/state.ts", "export function setState(x: number): void {\n  console.log(\"A\", x);\n}\n"),
    ("b/state.ts", "export function setState(y: string): void {\n  console.log(\"B\", y);\n}\n"),
    ("lib/helper.py", "def helper():\n    return 1\n"),
    ("Zeta.ts", "export const zeta = 1;\n"),
];

/// One run of the binary.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub code: i32,
    pub out: String,
    pub err: String,
}

/// A project at `repo/` with its machine state at `state/`, outside the project so nothing of it is indexed. The
/// machine server a run starts there is stopped when the project is dropped.
pub struct Project {
    pub dir: TempDir,
    /// Held by a static (`indexed_once`), so never dropped: each run gets a state folder of its own instead, whose
    /// server is stopped when the run ends.
    shared: bool,
}

impl Project {
    /// `files` written under `repo/`, then `init --yes` through the binary.
    pub fn indexed(tag: &str, files: &[(&str, &str)]) -> Project {
        Project::build(TempDir::new(tag), files, false)
    }

    /// `indexed`, for a fixture a static holds for the whole process: a static is never dropped, so its folder is
    /// named after `tag` and this worktree (not the process) and cleared before it is built, leaving at most one
    /// folder per fixture and worktree behind instead of one per run.
    pub fn indexed_once(tag: &str, files: &[(&str, &str)]) -> Project {
        let mut hasher = DefaultHasher::new();
        env!("CARGO_MANIFEST_DIR").hash(&mut hasher);
        let raw = std::env::temp_dir().join(format!("ccting-{tag}-{:x}", hasher.finish()));
        let _ = std::fs::remove_dir_all(&raw);
        std::fs::create_dir_all(&raw).unwrap();
        Project::build(TempDir { path: std::fs::canonicalize(&raw).unwrap() }, files, true)
    }

    fn build(dir: TempDir, files: &[(&str, &str)], shared: bool) -> Project {
        let project = Project { dir, shared };
        for (path, text) in files {
            let path = project.repo().join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        std::fs::create_dir_all(project.repo()).unwrap();
        let init = project.run(&["init", "--yes"]);
        assert_eq!(init.code, 0, "{init:?}");
        project
    }

    pub fn repo(&self) -> PathBuf {
        self.dir.join("repo")
    }

    pub fn repo_text(&self) -> String {
        self.repo().to_str().unwrap().to_string()
    }

    /// The binary with `args`, from `repo/`.
    pub fn run(&self, args: &[&str]) -> Outcome {
        self.run_in(&self.repo(), &[], args)
    }

    /// The binary with `args` from `cwd`, with `env` on top of the harness's environment.
    pub fn run_in(&self, cwd: &Path, env: &[(&str, &str)], args: &[&str]) -> Outcome {
        if !self.shared {
            return ccting(cwd, &self.dir.join("state"), env, args);
        }
        let scratch = TempDir::new("cli-nav-run-state");
        let server = ServerStop(scratch.join("state"));
        ccting(cwd, &server.0, env, args)
    }

    /// The store's file records, in its order (by path).
    pub fn records(&self) -> Vec<FileRecord> {
        let store = Store::open_reader(&database_path(&self.repo())).unwrap();
        let records = store.all_files().unwrap();
        store.close().unwrap();
        records
    }

    /// Each indexed path's language (as the index names it) and symbol count.
    pub fn metadata(&self) -> HashMap<String, (String, u32)> {
        self.records().into_iter().map(|r| (language(&r), r)).map(|(lang, r)| (r.path, (lang, r.node_count))).collect()
    }

    /// What `node` must print and exit with for `handler_args`: `handle_node`'s first text and a newline, 1 when it
    /// is an error.
    pub fn node_answer(&self, handler_args: Value) -> (i32, String) {
        let project = IndexedProject::open(&self.repo()).unwrap();
        let result = handle_node(&project, handler_args.as_object().unwrap(), None);
        project.close().unwrap();
        (i32::from(result.is_error), format!("{}\n", result.content[0].text))
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        drop(ServerStop(self.dir.join("state")));
    }
}

/// Stops the machine server of the state folder it holds when dropped (`daemon --stop` with that
/// `CCTING_STATE_DIR`), so a server a run started is asked to stop before the folder goes: a caller declares
/// it after the folder's owner, so it drops first. A folder that was never made had no server, so there is
/// nothing to stop.
pub struct ServerStop(pub PathBuf);

impl Drop for ServerStop {
    fn drop(&mut self) {
        if self.0.exists() {
            let stopped = try_bounded_output(
                Command::new(env!("CARGO_BIN_EXE_ccting"))
                    .args(["daemon", "--stop"])
                    .current_dir(std::env::temp_dir())
                    .stdin(Stdio::null())
                    .env("CCTING_STATE_DIR", &self.0),
                None,
                LIMIT,
            );
            if let Err(evidence) = stopped {
                eprintln!("{evidence}");
            }
        }
    }
}

/// The language name a file record carries on the wire (`typescript`, `python`).
pub fn language(record: &FileRecord) -> String {
    serde_json::to_value(&record.language).unwrap().as_str().unwrap().to_string()
}

/// The one fixture of `FIXTURE_FILES`, indexed once for every test of the process (`indexed_once`).
pub fn fixture() -> &'static Project {
    static FIXTURE: OnceLock<Project> = OnceLock::new();
    FIXTURE.get_or_init(|| Project::indexed_once("cli-nav-fixture", FIXTURE_FILES))
}

/// `outcome` with the rest of every stdout line that starts with `Index: ` replaced by `[state]`: the fixture's
/// revision and write count may differ between runs, so a text answer is compared with its `Index:` lines masked.
pub fn masked(outcome: Outcome) -> Outcome {
    let out = outcome
        .out
        .split_inclusive('\n')
        .map(|line| match line.strip_prefix("Index: ") {
            Some(rest) if rest.ends_with('\n') => "Index: [state]\n".to_string(),
            Some(_) => "Index: [state]".to_string(),
            None => line.to_string(),
        })
        .collect();
    Outcome { out, ..outcome }
}

/// `answer` as a text answer of `files` or `query` ends on a fresh index (SPEC-ting-server rule 53): without
/// its trailing newlines, one blank line, then the one layer's `Index:` line, masked as `masked` masks it.
pub fn with_state(answer: &str) -> String {
    format!("{}\n\nIndex: [state]\n", answer.trim_end_matches('\n'))
}

pub fn ccting(cwd: &Path, state: &Path, env: &[(&str, &str)], args: &[&str]) -> Outcome {
    let output = bounded_output(
        Command::new(env!("CARGO_BIN_EXE_ccting"))
            .args(args)
            .current_dir(cwd)
            .stdin(Stdio::null())
            .env("CCTING_STATE_DIR", state)
            .env_remove("CODETEAM_SESSION")
            .env_remove("CCTING_TOKENS_SAVED")
            .env("XDG_CONFIG_HOME", state.join("config"))
            .env_remove("CCTING_NO_DAEMON")
            .env("CCTING_NO_WATCHDOG", "1")
            .env("CCTING_PPID_POLL_MS", "0")
            .env("CCTING_NO_WATCH", "1")
            .env("CCTING_UNICODE", "1")
            .env_remove("CCTING_ASCII")
            .env_remove("CCTING_DIR")
            .env_remove("NO_COLOR")
            .env_remove("FORCE_COLOR")
            .env_remove("CI")
            .envs(env.iter().copied()),
        None,
        LIMIT,
    );
    Outcome {
        code: output.status.code().unwrap_or(-1),
        out: String::from_utf8(output.stdout).unwrap(),
        err: String::from_utf8(output.stderr).unwrap(),
    }
}
