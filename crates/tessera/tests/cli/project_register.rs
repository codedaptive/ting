// codechi:test rit
//! `project register` through the built binary and the machine server it reaches, against a state dir in a temporary
//! folder; the `Server` fixture stops that server at the end.

use crate::process_slot::process_slot;
use crate::project_register_command::worktree;
use crate::cli_server::Server;
use ::builder::registry::{project_layer_of, registered_project_of, ProjectKind, ProjectLayer, PROJECT_FLAG_PINNED};
use std::path::Path;
use std::process::Command;

#[test]
fn zit_register_records_the_layer_refuses_another_base_and_does_not_pin() {
    let _slot = process_slot(false);
    let (fixture, folder) = worktree("project-register-binary");
    let state = fixture.dir.join("state");
    let server = Server::new(state.clone());
    let base = fixture.repo();
    let other = fixture.dir.join("other");
    assert!(Command::new("git")
        .args(["worktree", "add", "-q", "--detach", "../other"])
        .current_dir(&base)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .status().unwrap().success());
    let canonical_folder = std::fs::canonicalize(&folder).unwrap().display().to_string();
    let canonical_base = std::fs::canonicalize(&base).unwrap().display().to_string();
    let expected = Some(ProjectLayer { root: canonical_folder.clone(), kind: ProjectKind::Overlay, base: canonical_base.clone() });
    let register = |base: &Path| {
        server.command(&fixture.dir)
            .arg("project")
            .arg("register")
            .arg(&folder)
            .arg("--base")
            .arg(base)
            .output()
            .unwrap()
    };
    let first = register(&base);
    assert_eq!(first.status.code(), Some(0), "stderr: {}", String::from_utf8_lossy(&first.stderr));
    assert_eq!(project_layer_of(&state, &folder), expected);
    assert_eq!(registered_project_of(&state, &folder).unwrap().common_dir, Some(std::fs::canonicalize(base.join(".git")).unwrap().display().to_string()));

    let second = register(&other);
    assert_eq!(second.status.code(), Some(1));
    let stderr = String::from_utf8(second.stderr).unwrap();
    assert!(stderr.contains(&format!("{canonical_folder} is registered as an overlay over {canonical_base}")), "{stderr}");
    assert_eq!(project_layer_of(&state, &folder), expected);
    assert_eq!(registered_project_of(&state, &folder).unwrap().flags & PROJECT_FLAG_PINNED, 0);
}

#[test]
fn rit_registered_overlay_builds_on_first_cli_request() {
    let _slot = process_slot(false);
    let fixture = crate::repo::Repo::new("cli-overlay");
    let server = Server::new(fixture.dir.join("state"));
    let cli = |args: &[&str]| {
        let output = server.command(&fixture.dir).args(args).env("CCTING_DIR", ".cli-overlay").output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8(output.stdout).unwrap()
    };
    cli(&["init", "-y", "repo"]);
    assert!(Command::new("git")
        .args(["worktree", "add", "-q", "--detach", "../wt"])
        .current_dir(fixture.repo())
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .status().unwrap().success());
    let root = fixture.dir.join("wt");
    std::fs::write(root.join("src/app/a.ts"), "export const overlayOnly = 2;\n").unwrap();
    cli(&["project", "register", "wt", "--base", "repo"]);
    let note = format!("Ting is building the index for {}", root.display());
    let output = server.command(&fixture.dir).args(["checkpoint", "--json", "wt"])
        .env("CCTING_DIR", ".cli-overlay").output().unwrap();
    assert_eq!(output.status.code(), Some(75), "{output:?}");
    let first: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(matches!(first["indexBuild"].as_str(), Some("building" | "queued")), "{first}");
    assert_eq!(first["root"], root.to_str().unwrap());
    assert!(first["message"].as_str().is_some_and(|message| message.contains(&note)), "{first}");
    cli(&["sync", "wt"]);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    loop {
        let output = server.command(&fixture.dir).args(["grep", "--json", "-p", "wt", "overlayOnly"])
            .env("CCTING_DIR", ".cli-overlay").output().unwrap();
        let answer = String::from_utf8_lossy(&output.stdout).into_owned();
        match output.status.code() {
            Some(0) => {
                let hits: serde_json::Value = serde_json::from_str(&answer).unwrap();
                assert!(hits.to_string().contains("src/app/a.ts"), "{hits}");
                break;
            }
            Some(75) => assert!(answer.contains(&note), "{output:?}"),
            _ => panic!("{output:?}"),
        }
        assert!(std::time::Instant::now() < deadline, "{answer}");
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

fn assert_mcp_building(server: &Server, dir: &Path, root: &str) {
    use std::io::{BufRead, BufReader, Write};
    use std::process::Stdio;

    let mut child = server.command(dir).args(["serve", "--mcp"])
        .env("CCTING_DIR", ".ccting")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut replies = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut request = |message: serde_json::Value| {
        writeln!(child.stdin.as_mut().unwrap(), "{message}").unwrap();
        let line = replies.next().unwrap().unwrap();
        serde_json::from_str::<serde_json::Value>(&line).unwrap()
    };
    let init = request(serde_json::json!({"jsonrpc":"2.0", "id":0, "method":"initialize", "params":{}}));
    assert_eq!(init["result"]["serverInfo"]["name"], "ccting", "{init}");
    let mut explore = crate::call(1, dir.join(root).to_str().unwrap());
    explore["params"]["arguments"]["query"] = "overlayOnly".into();
    let reply = request(explore);
    assert!(child.wait().unwrap().success());
    assert!(crate::text(&reply).contains("Ting is building the index for"), "{reply}");
}

#[test]
fn rit_older_formats_rebuild_by_registry_on_first_touch() {
    let _slot = process_slot(false);
    let fixture = crate::repo::Repo::new("older-formats");
    let state = fixture.dir.join("state");
    let cli = |server: &Server, args: &[&str]| {
        let output = server.command(&fixture.dir).args(args).env("CCTING_DIR", ".ccting").output().unwrap();
        assert!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8(output.stdout).unwrap()
    };
    let server = Server::new(state.clone());
    cli(&server, &["init", "-y", "repo"]);
    assert!(Command::new("git").args(["worktree", "add", "-q", "--detach", "../wt"])
        .current_dir(fixture.repo()).env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").status().unwrap().success());
    cli(&server, &["project", "register", "wt", "--base", "repo"]);
    std::fs::write(fixture.dir.join("wt/src/app/a.ts"), "export const overlayOnly = 2;\n").unwrap();
    let ready = |server: &Server, root: &str| {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        loop {
            let output = server.command(&fixture.dir).args(["checkpoint", "--json", root])
                .env("CCTING_DIR", ".ccting").output().unwrap();
            let answer: serde_json::Value = serde_json::from_slice(&output.stdout)
                .unwrap_or_else(|_| panic!("{output:?}"));
            match output.status.code() {
                Some(0) if answer.is_object() && answer.get("indexBuild").is_none() => break,
                Some(75) if matches!(answer["indexBuild"].as_str(), Some("building" | "queued")) => {}
                _ => panic!("{output:?}"),
            }
            assert!(std::time::Instant::now() < deadline, "{answer}");
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    };
    let built = std::time::Instant::now() + std::time::Duration::from_secs(60);
    loop {
        let output = server.command(&fixture.dir).args(["grep", "--json", "-p", "wt", "overlayOnly"])
            .env("CCTING_DIR", ".ccting").output().unwrap();
        let answer = String::from_utf8_lossy(&output.stdout).into_owned();
        if output.status.success() && answer.contains("src/app/a.ts") {
            break;
        }
        assert!(std::time::Instant::now() < built, "{answer}");
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    drop(server);
    let base = fixture.repo().join(".ccting/ccting.db");
    for root in ["wt", "repo"] {
        let path = fixture.dir.join(root).join(".ccting/ccting.db");
        for (version, op) in [11, 10, 9].into_iter().flat_map(|version| {
            ["mcp", "sync", "index"].map(|op| (version, op))
        }) {
            let db = rusqlite::Connection::open(&path).unwrap();
            assert_eq!(db.execute("UPDATE _storagekit_migrations SET version=?1 WHERE kit_id='tessera.store'", [version]).unwrap(), 1);
            db.execute("CREATE TABLE old_only(id INTEGER)", []).unwrap();
            drop(db);
            let before = std::fs::read(&base).unwrap();
            let server = Server::new(state.clone());
            match op {
                "mcp" => assert_mcp_building(&server, &fixture.dir, root),
                "sync" => {
                    let answer = cli(&server, &[op, root]);
                    assert!(answer.contains("Ting is building"), "{answer}");
                }
                _ => { cli(&server, &[op, root]); }
            }
            ready(&server, root);
            if root == "wt" {
                assert!(cli(&server, &["grep", "--json", "-p", root, "overlayOnly"]).contains("src/app/a.ts"));
                assert_eq!(std::fs::read(&base).unwrap(), before);
                assert!(matches!(store::Store::open_reader(&path), Err(store::StoreError::OverlayNeedsBase { .. })));
            } else {
                assert!(store::Store::open_reader(&path).unwrap().write_count().unwrap() > 0);
            }
            drop(server);
            let db = rusqlite::Connection::open(&path).unwrap();
            assert_eq!(db.query_row("SELECT version FROM _storagekit_migrations WHERE kit_id='tessera.store'", [], |r| r.get::<_, i32>(0)).unwrap(), store::schema::STORE_SCHEMA_VERSION);
            assert_eq!(db.query_row("SELECT count(*) FROM sqlite_master WHERE name='old_only'", [], |r| r.get::<_, i32>(0)).unwrap(), 0);
        }
    }
}
