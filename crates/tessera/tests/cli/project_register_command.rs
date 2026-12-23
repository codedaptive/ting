// codechi:test rit
use crate::process_slot::process_slot;
use crate::repo::Repo;
use ::builder::registry::{list_registered_projects, project_layer_of, register_project, registered_project_of, RegisterOptions};
use ::cli_support::{ServeEnv, ASCII_GLYPHS};
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::server_host::builder::{BuilderOnDemand, ProjectBuilder};
use ::server_host::daemon::{Daemon, ServerPaths};
use ::server_host::engine::Engine;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

pub(crate) fn worktree(tag: &str) -> (Repo, PathBuf) {
    let repo = Repo::new(tag);
    assert!(Command::new("git")
        .args(["worktree", "add", "-q", "--detach", "../wt"])
        .current_dir(repo.repo())
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .status().unwrap().success());
    let folder = repo.dir.join("wt");
    (repo, folder)
}

/// A machine server on a state dir, served by this process with the built binary as its builder; dropping it
/// stops the server and then the builder, also when a row panics.
struct RunningServer {
    daemon: Daemon,
    builder: Arc<BuilderOnDemand>,
}

impl RunningServer {
    fn start(state: &Path) -> Self {
        std::fs::create_dir_all(state).unwrap();
        let builder = Arc::new(BuilderOnDemand::new(Path::new(env!("CARGO_BIN_EXE_ccting")), state));
        let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
            .with_builder(builder.clone());
        // The command replaces a server of another version, so this one carries the binary's own.
        let daemon = Daemon::start(&ServerPaths::for_state_dir(state).unwrap(), engine, env!("CARGO_PKG_VERSION"), None).unwrap();
        Self { daemon, builder }
    }
}

impl Drop for RunningServer {
    fn drop(&mut self) {
        self.daemon.stop();
        self.builder.stop();
    }
}

#[test]
fn zit_project_register_command() {
    let _slot = process_slot(false);
    let mut failures = Vec::new();
    for case in ["over a working copy", "relative base", "recorded common dir", "missing folder", "missing base"] {
        let result = std::panic::catch_unwind(|| {
            let (repo, wt) = worktree(&format!("register-over-{}", case.replace(' ', "-")));
            let state = repo.dir.join("state");
            let folder = if case == "missing folder" { repo.dir.join("missing-folder") } else { wt };
            let base = match case {
                "missing base" => repo.dir.join("missing-base"),
                _ => repo.repo(),
            };
            if case == "recorded common dir" {
                register_project(&state, &folder, &RegisterOptions {
                    common_dir: Some("/recorded/.git".into()),
                    ..RegisterOptions::default()
                }).unwrap();
            }
            let _server = RunningServer::start(&state);
            let args = vec!["register".into(), folder.display().to_string(), "--base".into(),
                if case == "relative base" { "repo".into() } else { base.display().to_string() }];
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = ::cli_host::project_command(
                &args, &repo.dir,
                &ServeEnv { state_dir: Some(state.to_str().unwrap().into()), ..ServeEnv::default() },
                &ASCII_GLYPHS, &mut out, &mut err,
            );
            let actual = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
            let message = "[OK] Registration is no longer needed, because a folder's chain comes from version control.\n";
            assert_eq!(actual, (0, message.to_string(), String::new()), "{case}");
            assert_eq!(project_layer_of(&state, &folder), None, "{case}");
            if case == "recorded common dir" {
                assert_eq!(registered_project_of(&state, &folder).unwrap().common_dir, Some("/recorded/.git".into()), "{case}");
            } else {
                assert!(list_registered_projects(&state).is_empty(), "{case}");
            }
        });
        if result.is_err() {
            failures.push(case);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
