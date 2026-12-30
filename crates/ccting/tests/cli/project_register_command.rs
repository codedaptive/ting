// codechi:test zit
use crate::cli_server::Server;
use crate::process_slot::process_slot;
use crate::repo::Repo;
use ::builder::registry::{list_registered_projects, register_project, registered_project_of, RegisterOptions};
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
    let cases = ["over a working copy", "relative base", "recorded common dir", "missing folder", "missing base", "a chain that loops back"];
    for case in cases {
        let result = std::panic::catch_unwind(|| {
            let (repo, wt) = worktree(&format!("register-over-{}", case.replace(' ', "-")));
            let state = repo.dir.join("state");
            let folder = if case == "missing folder" { repo.dir.join("missing-folder") } else { wt.clone() };
            let base = match case {
                "missing base" => repo.dir.join("missing-base").display().to_string(),
                "relative base" => "repo".into(),
                _ => repo.repo().display().to_string(),
            };
            if case == "recorded common dir" {
                register_project(&state, &folder, &RegisterOptions {
                    common_dir: Some("/recorded/.git".into()),
                    ..RegisterOptions::default()
                }).unwrap();
            }
            let _server = RunningServer::start(&state);
            let register = |folder: &Path, base: &str| {
                let args = vec!["register".into(), folder.display().to_string(), "--base".into(), base.into()];
                let (mut out, mut err) = (Vec::new(), Vec::new());
                let code = ::cli_host::project_command(
                    &args, &repo.dir,
                    &ServeEnv { state_dir: Some(state.to_str().unwrap().into()), ..ServeEnv::default() },
                    &ASCII_GLYPHS, &mut out, &mut err,
                );
                (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
            };
            let message = "[OK] Registration is no longer needed, because a folder's chain comes from version control.\n";
            if case == "a chain that loops back" {
                assert_eq!(register(&repo.repo(), &wt.display().to_string()), (0, message.to_string(), String::new()), "{case}: setup");
            }
            assert_eq!(register(&folder, &base), (0, message.to_string(), String::new()), "{case}");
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

#[test]
fn zit_project_register_without_a_server_answers_alone() {
    let _slot = process_slot(false);
    let home = Repo::new("register-no-server-state");
    let afile = home.dir.join("afile");
    std::fs::write(&afile, "not a directory").unwrap();
    let state = afile.join("state");
    let (fixture, wt) = worktree("register-no-server");
    let message = "[OK] Registration is no longer needed, because a folder's chain comes from version control.\n";
    let base = fixture.repo().display().to_string();
    let wt = wt.display().to_string();
    let rows: [(&str, Vec<&str>); 4] = [
        ("register", vec!["register", &wt, "--base", &base]),
        ("seed", vec!["seed", &wt]),
        ("pin", vec!["pin", &wt]),
        ("unpin", vec!["unpin", &wt]),
    ];
    let mut failures = Vec::new();
    for (case, args) in rows {
        let output = Server::new(state.clone())
            .command(&fixture.dir)
            .env("CCTING_ASCII", "1")
            .env("NO_COLOR", "1")
            .arg("project").args(&args)
            .output().unwrap();
        let actual = (output.status.code(), String::from_utf8(output.stdout).unwrap(), String::from_utf8(output.stderr).unwrap());
        if actual != (Some(0), message.to_string(), String::new()) {
            failures.push((case, actual));
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
