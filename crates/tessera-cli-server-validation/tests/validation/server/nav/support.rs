//! The navigation commands' harness: the binary run as a user runs it, a project indexed through the binary's
//! `init`, and what the owners answer for the same index (the store's file records, `handle_node`).

mod output;
pub use output::*;

use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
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
    dir: TempDir,
}

// Each feature owns its read-only examples. Keep failed starts as well, so
// every affected row reports the same cause without retrying the same init.
thread_local! {
    static PROJECTS: RefCell<HashMap<&'static str, Result<Rc<Project>, Outcome>>> = RefCell::default();
}

pub struct Fixtures;

impl Drop for Fixtures {
    fn drop(&mut self) {
        PROJECTS.with(|projects| projects.borrow_mut().clear());
    }
}

impl Project {
    pub fn indexed_once(tag: &'static str, files: &[(&str, &str)]) -> Rc<Project> {
        PROJECTS.with(|projects| {
            projects.borrow_mut().entry(tag).or_insert_with(|| Self::build(tag, files).map(Rc::new))
                .as_ref().unwrap_or_else(|out| panic!("{tag} init: {out:?}")).clone()
        })
    }

    /// A writable project always has a private server and index.
    pub fn indexed(tag: &str, files: &[(&str, &str)]) -> Project {
        Self::build(tag, files).unwrap_or_else(|out| panic!("{tag} init: {out:?}"))
    }

    fn build(tag: &str, files: &[(&str, &str)]) -> Result<Project, Outcome> {
        let project = Project { dir: TempDir::new(tag) };
        for (path, text) in files {
            let path = project.repo().join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        std::fs::create_dir_all(project.repo()).unwrap();
        let init = project.run(&["init", "--yes"]);
        if init.code == 0 { Ok(project) } else { Err(init) }
    }

    pub fn state(&self) -> PathBuf {
        self.dir.join("state")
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
        ccting(cwd, &self.state(), env, args)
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
        drop(ServerStop(self.state()));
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
            let _ = Command::new(env!("CARGO_BIN_EXE_ccting-accept"))
                .args(["daemon", "--stop"])
                .current_dir(std::env::temp_dir())
                .stdin(Stdio::null())
                .env("CCTING_STATE_DIR", &self.0)
                .output();
        }
    }
}
