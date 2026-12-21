// codechi:test zit

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::cli_support::ServeEnv;
use ::index::{index_repo, IndexOptions, NoSearchSink};
use ::repo_state::GitVcs;
use ::server_host::control::stop_server;
use ::server_host::daemon::ServerPaths;
use ::store::{location::database_path, Store};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::fixture::{git, TempDir};
use crate::overlay_opener::{output_before, MovedBase};
use crate::process_slot::process_slot;

#[test]
#[ignore]
fn server_process() {
    let env = ServeEnv {
        state_dir: Some(std::env::var("TEST_SERVER_STATE").unwrap()),
        builder_program: Some(PathBuf::from(std::env::var_os("TEST_BUILDER").unwrap())),
        no_watchdog: Some("1".into()),
        ppid_poll: Some("0".into()),
        ..ServeEnv::default()
    };
    assert_eq!(::cli_host::run_server_process(::cli::registry::tool_registry(), &env, &mut Vec::new()), 0);
}

struct TestServer {
    child: Child,
    paths: ServerPaths,
}

impl TestServer {
    fn start(state: &Path, script_dir: &Path) -> Self {
        std::fs::create_dir_all(state).unwrap();
        let script = script_dir.join("silent-builder.sh");
        std::fs::write(&script, "#!/bin/sh\nwhile IFS= read -r line; do printf '%s\\n' \"$line\" >> \"$0.lines\"; done\n").unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let child = Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "never_queue_open::server_process"])
            .env("TEST_SERVER_STATE", state)
            .env("TEST_BUILDER", script)
            .env("CCTING_FRESH_TIMEOUT_MS", "0")
            .stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        let mut server = Self { child, paths: ServerPaths::for_state_dir(state).unwrap() };
        let deadline = Instant::now() + Duration::from_secs(20);
        while !server.paths.sockets.iter().any(|socket| socket.exists()) {
            assert!(server.child.try_wait().unwrap().is_none(), "server exited before listening");
            assert!(Instant::now() < deadline, "server did not listen before deadline");
            std::thread::sleep(Duration::from_millis(10));
        }
        server
    }

    fn call(&self, root: &Path) -> Option<std::process::Output> {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ccting"));
        command.current_dir(root)
            .args(["callers", "target", "-p", root.to_str().unwrap()])
            .env("CCTING_STATE_DIR", &self.paths.state_dir)
            .env("XDG_CONFIG_HOME", self.paths.state_dir.join("config"))
            .env("CCTING_NO_WATCH", "1")
            .env("CCTING_NO_WATCHDOG", "1")
            .env("CCTING_PPID_POLL_MS", "0")
            .env("CCTING_FRESH_TIMEOUT_MS", "0")
            .env_remove("CODETEAM_SESSION")
            .env_remove("CCTING_NO_DAEMON");
        output_before(&mut command, Instant::now() + Duration::from_secs(20))
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        stop_server(&self.paths, None, Duration::from_secs(2));
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
    }
}

#[test]
fn zit_unbuilt_overlay_answers_the_building_note_at_once() {
    let _slot = process_slot(false);
    let tree = TempDir::new("never-queue-unbuilt");
    let base = tree.path.join("base");
    std::fs::create_dir_all(&base).unwrap();
    std::fs::write(base.join("base.ts"), "export function target() {}\n").unwrap();
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "base"]);
    let vcs = GitVcs::default();
    let store = Store::open_writer(&database_path(&base)).unwrap();
    let options = IndexOptions { git: Some(&vcs), threads: 1, ..IndexOptions::default() };
    assert!(index_repo(&base, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    drop(store);
    let overlay = tree.path.join("overlay");
    git(&base, &["worktree", "add", "-q", "--detach", overlay.to_str().unwrap(), "HEAD"]);
    let state = tree.path.join("state");
    register_project_over(&state, &overlay, &RegisterOptions {
        base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay),
        ..RegisterOptions::default()
    }, &vcs).unwrap();
    let server = TestServer::start(&state, &tree.path);
    let output = server.call(&overlay).expect("unbuilt overlay call exceeded 20 second deadline");
    let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert!(text.contains("Ting is building the index for"), "{text}");
    assert!(text.contains(overlay.to_str().unwrap()), "{text}");
}

#[test]
fn zit_overlay_over_a_gone_base_answers_the_failure_naming_it() {
    let _slot = process_slot(false);
    let tree = TempDir::new("never-queue-gone-base");
    let base = tree.path.join("base");
    std::fs::create_dir_all(&base).unwrap();
    std::fs::write(base.join("base.ts"), "export function target() {}\n").unwrap();
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "base"]);
    let vcs = GitVcs::default();
    let store = Store::open_writer(&database_path(&base)).unwrap();
    let options = IndexOptions { git: Some(&vcs), threads: 1, ..IndexOptions::default() };
    assert!(index_repo(&base, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    drop(store);
    let overlay = tree.path.join("overlay");
    git(&base, &["worktree", "add", "-q", "--detach", overlay.to_str().unwrap(), "HEAD"]);
    let state = tree.path.join("state");
    register_project_over(&state, &overlay, &RegisterOptions {
        base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay),
        ..RegisterOptions::default()
    }, &vcs).unwrap();
    let gone = ::shared::git::canonical_path(&base);
    std::fs::remove_dir_all(&base).unwrap();
    let server = TestServer::start(&state, &tree.path);
    let output = server.call(&overlay).expect("gone base overlay call exceeded 20 second deadline");
    let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert!(text.contains(&format!("{} is gone", gone.display())), "{text}");
    assert!(!text.contains("Ting is building the index for"), "{text}");
    drop(server);
    let lines = std::fs::read_to_string(tree.path.join("silent-builder.sh.lines")).unwrap_or_default();
    assert!(!lines.contains(r#""op":"ensure""#), "{lines}");
}

#[test]
fn zit_stale_overlay_answers_rule_11_guidance_at_once() {
    let _slot = process_slot(false);
    let fixture = MovedBase::new("never-queue-stale");
    let server = TestServer::start(&fixture.state, fixture.state.parent().unwrap());
    let output = server.call(&fixture.overlay).expect("stale overlay call exceeded 20 second deadline");
    let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert!(text.contains("is being brought up to date over its base's new revision"), "{text}");
    assert!(!text.contains("Ting is building the index for"), "{text}");
}
