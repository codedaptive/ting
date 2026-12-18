// codechi:test zit

use crate::cli_server::Server;
use crate::process_slot::process_slot;
use std::process::{Command, Output};
use std::time::{Duration, Instant};

#[test]
fn zit_status_on_a_built_layer_after_its_builder_exited() {
    let _slot = process_slot(false);
    let fixture = crate::repo::Repo::new("status-built-layer");
    let state = fixture.dir.join("state");
    let wt = fixture.dir.join("wt");
    let run = |server: &Server, args: &[&str]| -> Output {
        server.command(&fixture.dir).args(args).env("CCTING_DIR", ".built-layer").output().unwrap()
    };
    let server = Server::new(state.clone());
    let init = run(&server, &["init", "-y", "repo"]);
    assert!(init.status.success(), "init: {}", String::from_utf8_lossy(&init.stderr));
    assert!(Command::new("git").args(["worktree", "add", "-q", "--detach", "../wt"])
        .current_dir(fixture.repo()).env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").status().unwrap().success());
    std::fs::write(wt.join("src/app/a.ts"), "export const overlayOnly = 2;\n").unwrap();
    let register = run(&server, &["project", "register", "wt", "--base", "repo"]);
    assert!(register.status.success(), "register: {}", String::from_utf8_lossy(&register.stderr));
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let output = run(&server, &["grep", "--json", "-p", "wt", "overlayOnly"]);
        if output.status.success() && String::from_utf8_lossy(&output.stdout).contains("src/app/a.ts") {
            break;
        }
        assert!(Instant::now() < deadline, "the layer did not build: {output:?}");
        std::thread::sleep(Duration::from_millis(50));
    }
    drop(server);

    let server = Server::new(state);
    let note = format!("Ting is building the index for {}", wt.display());
    let json = run(&server, &["status", "--json", "wt"]);
    let stdout = String::from_utf8_lossy(&json.stdout);
    assert_eq!(json.status.code(), Some(0), "status --json: {json:?}");
    assert!(!stdout.contains(&note), "status --json gave the building note: {stdout}");
    let answer: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap_or_else(|_| panic!("{json:?}"));
    assert_eq!(answer["layerBuild"]["state"].as_str(), Some("built"), "{answer}");

    let text = run(&server, &["status", "wt"]);
    let stdout = String::from_utf8_lossy(&text.stdout);
    assert_eq!(text.status.code(), Some(0), "status: {text:?}");
    assert!(!stdout.contains(&note), "status gave the building note: {stdout}");
    assert!(stdout.contains("Layer build: built"), "{stdout}");
}
