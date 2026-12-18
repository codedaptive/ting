// codechi:test zit

use crate::cli_server::Server;
use crate::process_slot::process_slot;
use crate::project_register_command::worktree;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[test]
fn zit_sync_on_a_building_or_queued_overlay_answers_at_once() {
    let _slot = process_slot(false);
    let (fixture, first) = worktree("overlay-sync-note");
    let base = fixture.repo();
    assert!(Command::new("git")
        .args(["worktree", "add", "-q", "--detach", "../other"])
        .current_dir(&base)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .status().unwrap().success());
    let second = fixture.dir.join("other");
    {
        let server = Server::outside_root();
        let init = server.command(&base).args(["init", "-y"]).arg(&base).output().unwrap();
        assert!(init.status.success(), "init: {}", String::from_utf8_lossy(&init.stderr));
    }
    let gate = fixture.dir.join("builder-gate");
    let server = Server::outside_root();
    for (index, root) in [&first, &second].into_iter().enumerate() {
        let mut command = server.command(&fixture.dir);
        command.args(["project", "register"]).arg(root).arg("--base").arg(&base);
        if index == 0 {
            command.env("CCTING_BUILDER_PROCESS_TEST_JOB_GATE", &gate);
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "register {}: {}", root.display(), String::from_utf8_lossy(&output.stderr));
    }
    let mut failures = Vec::new();
    for root in [&first, &second] {
        let mut child = server.command(&fixture.dir).arg("sync").arg(root)
            .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            if child.try_wait().unwrap().is_some() {
                let output = child.wait_with_output().unwrap();
                let stdout = String::from_utf8_lossy(&output.stdout);
                let note = ::server_core::protocol::building_note::building_note(root);
                if output.status.code() != Some(0) || !stdout.contains(&note) {
                    failures.push(format!("{}: expected exit 0 and {note:?}; got {:?}, stdout {stdout:?}, stderr {:?}",
                        root.display(), output.status.code(), String::from_utf8_lossy(&output.stderr)));
                }
                break;
            }
            if Instant::now() >= deadline {
                child.kill().unwrap();
                child.wait().unwrap();
                failures.push(format!("{}: sync did not answer within 30 seconds", root.display()));
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    std::fs::write(&gate, "open").unwrap();
    drop(server);
    assert!(failures.is_empty(), "overlay sync assertions:\n{}", failures.join("\n"));
}
