//! `BlastRepo`: a real git repository in a temp folder, its history built by the test, then indexed by sync's
//! `index_repo`, for `blast` and its diff and store seams end to end.

pub use super::git_repo::BlastRepo;
use std::sync::Arc;

use serde_json::Value;
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::{OpenProjects, ProjectOpener};
use ::server_core::protocol::{Tool, ToolCall, ToolResult};
use ::tool_blast::handlers::blast::{blast_definition, handle_blast, BlastTool};
use ::tool_support::project::{open_indexed_project, IndexedProject};
use ::tool_support::registry::ProjectTool;

impl BlastRepo {
    /// The project opened on its own, for reading the index directly.
    pub fn project(&self) -> IndexedProject {
        IndexedProject::open(&self.root).unwrap()
    }

    /// Calls `blast` with `args` as the server does, from a session anchored at the root with `focus`.
    pub fn blast(&self, args: Value, focus: &[&str]) -> ToolResult {
        let Value::Object(args) = args else { panic!("not an object") };
        let opener: ProjectOpener = Arc::new(open_indexed_project);
        let call = ToolCall {
            project_path: self.root.clone(),
            focus: focus.iter().map(|f| f.to_string()).collect(),
            args,
            anchor: RepoAnchor { launch_dir: self.root.clone(), root: self.root.clone(), common_dir: None },
            projects: Arc::new(OpenProjects::new(opener, None)),
        };
        let result = blast_tool().call(&call).unwrap();
        assert_eq!(result.content.len(), 1);
        result
    }

    /// The text of an answer that is not an error.
    pub fn blast_text(&self, args: Value, focus: &[&str]) -> String {
        let result = self.blast(args, focus);
        assert!(!result.is_error, "{}", result.content[0].text);
        result.content[0].text.clone()
    }
}

/// The tool as the server registers it (`blast`, with the worktree notice).
fn blast_tool() -> BlastTool {
    BlastTool {
        project: ProjectTool {
            name: "blast",
            definition: blast_definition,
            answer: handle_blast,
            worktree_notice: true,
        },
    }
}

impl BlastRepo {
    /// Both writers have closed before these fixtures seed their new worktree. On macOS stage
    /// the closed files in-process so the test runner can trace the copy (system cp is protected).
    /// The builder still installs the database and stamps its copied-in state.
    pub fn seed_closed_index(&self, target: &std::path::Path) {
        #[cfg(not(target_os = "macos"))]
        ::builder_seed::seed_from_sibling(target, &self.root, None, None).unwrap();

        #[cfg(target_os = "macos")]
        {
            use ::store::location::{database_path, index_dir};
            use std::fs;
            let source = database_path(&self.root);
            let dir = index_dir(target);
            fs::create_dir_all(&dir).unwrap();
            let staged = dir.join(::builder_seed::staging_name(std::process::id(), "abc"));
            fs::copy(&source, &staged).unwrap();
            ::builder_seed::install_staged(target, staged).unwrap();

            // Restore the matching closed search generations before opening any reader.
            let sidecar = ::search_sidecar::search_sidecar_path(&source);
            let stem = sidecar.file_stem().unwrap().to_str().unwrap();
            for entry in fs::read_dir(index_dir(&self.root)).unwrap() {
                let entry = entry.unwrap();
                let name = entry.file_name();
                let name = name.to_str().unwrap();
                if name.starts_with(stem) && name.ends_with(".db") {
                    fs::copy(entry.path(), dir.join(name)).unwrap();
                }
            }
        }
    }
}

/// These repositories have no Jin records. Run just this table with an absent fixture-local
/// Jin so blast cannot pick up the developer's installation. Set the environment on a child
/// process because other tests and their Git commands can be running on neighbouring threads.
pub fn without_jin(register: fn(&mut crate::Cases)) {
    const FIXTURE_JIN: &str = "./.git/ccjin";
    if std::env::var("CCTING_JIN").as_deref() == Ok(FIXTURE_JIN) {
        let mut cases = crate::Cases::default();
        register(&mut cases);
        cases.finish(4);
        return;
    }
    let thread = std::thread::current();
    let name = thread.name().expect("named test thread");
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name])
        .env("CCTING_JIN", FIXTURE_JIN)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "{name}: {stdout}\n{}", String::from_utf8_lossy(&output.stderr)
    );
}
