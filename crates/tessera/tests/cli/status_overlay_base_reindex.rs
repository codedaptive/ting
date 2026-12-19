// codechi:test zit

use crate::catch_up_ends::catch_up_ends;
use crate::cli_server::Server;
use crate::process_slot::process_slot;
use crate::repo::Repo;
use crate::wait_for_catch_up::wait_for_catch_up;
use std::process::{Command, Output};
use std::time::{Duration, Instant};

#[test]
fn zit_status_on_an_overlay_answers_through_its_base_reindex() {
    let _slot = process_slot(false);
    let fixture = Repo::new("status-overlay-reindex");
    let wt = fixture.dir.join("wt");
    let server = Server::new(fixture.dir.join("state"));
    let run = |args: &[&str]| -> Output {
        server.command(&fixture.dir).args(args).env("CCTING_DIR", ".overlay-reindex").output().unwrap()
    };
    let init = run(&["init", "-y", "repo"]);
    assert!(init.status.success(), "init: {init:?}");
    assert!(Command::new("git").args(["worktree", "add", "-q", "--detach", "../wt"])
        .current_dir(fixture.repo()).env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").status().unwrap().success());
    std::fs::write(wt.join("src/app/a.ts"), "export const overlayOnly = 2;\n").unwrap();
    let register = run(&["project", "register", "wt", "--base", "repo"]);
    assert!(register.status.success(), "register: {register:?}");
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        let output = run(&["grep", "--json", "-p", "wt", "overlayOnly"]);
        if output.status.success() && String::from_utf8_lossy(&output.stdout).contains("src/app/a.ts") {
            break;
        }
        assert!(Instant::now() < deadline, "the layer did not build: {output:?}");
        std::thread::sleep(Duration::from_millis(50));
    }
    let status = run(&["status", "wt"]);
    assert!(status.status.success(), "initial status: {status:?}");
    std::fs::write(fixture.repo().join("src/app/base-new.ts"), "export const baseOnlyAfterReindex = 3;\n").unwrap();
    let before = catch_up_ends(&server.state, &wt).len();
    let index = run(&["index", "repo"]);
    assert!(index.status.success(), "base index: {index:?}");
    wait_for_catch_up(&server.state, &wt, before);

    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        let status = run(&["status", "wt"]);
        let text = format!("{}{}", String::from_utf8_lossy(&status.stdout), String::from_utf8_lossy(&status.stderr));
        assert_eq!(status.status.code(), Some(0), "overlay status after base reindex: {status:?}");
        assert!(!text.contains("Failed to get status"), "overlay status after base reindex: {status:?}");
        if !text.contains("is being brought up to date over its base's new revision") {
            break;
        }
        assert!(Instant::now() < deadline, "overlay did not catch up; status: {status:?}");
        std::thread::sleep(Duration::from_millis(50));
    }
}
