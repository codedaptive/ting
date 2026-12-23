// codechi:test zit

use crate::cli_server::Server;
use crate::process_slot::process_slot;
use crate::project_register_command::worktree;
use std::process::Stdio;
use std::time::{Duration, Instant};

#[test]
fn zit_status_on_overlay_with_unbuilt_base() {
    let _slot = process_slot(false);
    let (fixture, wt) = worktree("status-unbuilt-base");
    let gate = fixture.dir.join("builder-gate");
    let server = Server::outside_root();
    crate::project_register::set_overlay(&server, &wt, &fixture.repo());

    let sync = server.command(&fixture.dir).arg("sync").arg(&wt)
        .env("CCTING_BUILDER_PROCESS_TEST_JOB_GATE", &gate)
        .output().unwrap();
    assert_eq!(sync.status.code(), Some(0), "{sync:?}");
    let note = ::server_core::protocol::building_note::building_note(&wt);
    assert!(String::from_utf8_lossy(&sync.stdout).contains(&note), "{sync:?}");

    let mut failures = Vec::new();
    for args in [&["status", "--json"][..], &["status"][..]] {
        let mut child = server.command(&wt).args(args)
            .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            if child.try_wait().unwrap().is_some() {
                let output = child.wait_with_output().unwrap();
                let stderr = String::from_utf8_lossy(&output.stderr);
                if !output.status.success() || stderr.contains("no index at") || stderr.contains("Failed") {
                    failures.push(format!("{args:?}: exit {:?}, stderr {stderr:?}", output.status.code()));
                }
                if args.len() == 2 {
                    match serde_json::from_slice::<serde_json::Value>(&output.stdout) {
                        Ok(answer) if answer.is_object()
                            && matches!(answer["layerBuild"]["state"].as_str(), Some("queued" | "running")) => {}
                        result => failures.push(format!("{args:?}: expected an object with queued or running layerBuild.state, got {result:?}")),
                    }
                } else {
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    if !stdout.contains("Layer build: queued") && !stdout.contains("Layer build: building") {
                        failures.push(format!("{args:?}: expected a queued or building layer line, got {stdout:?}"));
                    }
                }
                break;
            }
            if Instant::now() >= deadline {
                child.kill().unwrap();
                child.wait().unwrap();
                failures.push(format!("{args:?}: status did not answer within 30 seconds"));
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    std::fs::write(&gate, "open").unwrap();
    drop(server);
    assert!(failures.is_empty(), "status assertions:\n{}", failures.join("\n"));
}
