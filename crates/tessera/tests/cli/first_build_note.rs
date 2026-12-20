// codechi:test rit
//! Commands during a first build answer with the building note.

use crate::cli_server::Server;
use crate::process_slot::process_slot;
use crate::repo::Repo;
use std::process::Stdio;
use std::time::{Duration, Instant};

#[test]
fn zit_a_command_during_a_first_build_answers_the_building_note() {
    let _slot = process_slot(false);
    let fixture = Repo::new("first-build-note");
    let root = fixture.repo();
    std::fs::write(root.join("src/auth.ts"), "export function util() {}\n").unwrap();
    let server = Server::outside_root();
    let mut init = server.command(&root).args(["init", "-y"]).arg(&root)
        .env("CCTING_BUILDER_COLD_BUILD_DELAY_MS", "3600000")
        .stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    let deadline = Instant::now() + Duration::from_secs(60);
    let lock = loop {
        if let Some(lock) = ::host_lock::writer::read_writer_lock(&root, ::host_lock::writer::REBUILD_LOCK_FILE) {
            if lock.mode == "cold-build" && !::store::location::is_initialized_in(&root, None) {
                break Some(lock);
            }
        }
        if Instant::now() >= deadline { break None; }
        std::thread::sleep(Duration::from_millis(20));
    };
    let rows: &[&[&str]] = &[
        &["affected", "src/auth.ts"],
        &["status"],
        &["explore", "util"],
        &["node", "util"],
    ];
    let outputs: Vec<_> = if lock.is_some() {
        rows.iter().map(|args| server.command(&root).args(*args).output().unwrap()).collect()
    } else {
        Vec::new()
    };
    let _ = init.kill();
    init.wait().unwrap();
    let lock = lock.expect("first build did not park with an uninitialized index");
    assert_eq!(lock.root.as_deref(), Some(root.to_str().unwrap()));
    let note = format!("Ting is building the index for {}", root.display());
    let failures: Vec<_> = rows.iter().zip(outputs).filter_map(|(args, output)| {
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        if output.status.code() == Some(0) && stdout.contains(&note)
            && !stderr.contains("not initialized") && !stderr.contains("isn't available")
            && !stderr.contains("An index rebuild") {
            None
        } else {
            Some(format!("{args:?}: expected exit 0, {note:?} on stdout and no rebuild warning; got {:?}, stdout {stdout:?}, stderr {stderr:?}", output.status.code()))
        }
    }).collect();
    assert!(failures.is_empty(), "building-note assertions:\n{}", failures.join("\n"));
}

#[test]
fn zit_a_command_during_the_body_of_a_first_build_answers_the_building_note() {
    let _slot = process_slot(false);
    let fixture = Repo::new("first-build-body-note");
    let root = fixture.repo();
    std::fs::write(root.join("src/auth.ts"), "export function util() {}\n").unwrap();
    let store = ::store::Store::open_writer(&::store::location::database_path(&root)).unwrap();
    store.begin_index_job(1000).unwrap();
    assert_eq!(store.write_count().unwrap(), 0);
    store.close().unwrap();
    assert!(matches!(
        ::host_lock::writer::try_acquire_writer_lock(&root, "cold-build", ::host_lock::writer::REBUILD_LOCK_FILE).unwrap(),
        ::host_lock::writer::WriterAcquire::Acquired { .. }
    ));
    let server = Server::outside_root();
    let rows: &[&[&str]] = &[
        &["affected", "src/auth.ts"],
        &["status"],
        &["explore", "util"],
        &["node", "util"],
    ];
    let note = format!("Ting is building the index for {}", root.display());
    let failures: Vec<_> = rows.iter().filter_map(|args| {
        let output = server.command(&root).args(*args).output().unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        if output.status.code() == Some(0) && stdout.contains(&note)
            && !stderr.contains("not initialized") && !stderr.contains("isn't available")
            && !stderr.contains("An index rebuild") {
            None
        } else {
            Some(format!("{args:?}: expected exit 0, {note:?} on stdout and no rebuild warning; got {:?}, stdout {stdout:?}, stderr {stderr:?}", output.status.code()))
        }
    }).collect();
    let json_failures = json_building_failures(&server, &root);
    ::host_lock::writer::release_writer_lock(&root, ::host_lock::writer::REBUILD_LOCK_FILE);
    assert!(failures.is_empty() && json_failures.is_empty(), "building-note assertions:\n{}", [failures, json_failures].concat().join("\n"));
}

fn json_building_failures(server: &Server, root: &std::path::Path) -> Vec<String> {
    let rows: &[&[&str]] = &[
        &["status", "--json"],
        &["status", "-j"],
        &["affected", "src/auth.ts", "--json"],
        &["callers", "util", "--json"],
        &["blast", "--format=json"],
        &["orphans", "--base", "HEAD", "--json"],
        &["symbol", "util", "--json"],
    ];
    rows.iter().filter_map(|args| {
        let output = server.command(root).args(*args).output().unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        let parsed = serde_json::from_str::<serde_json::Value>(stdout.trim());
        if output.status.code() == Some(75) && parsed.as_ref().is_ok_and(|answer| is_building_answer(root, answer)) {
            None
        } else {
            Some(format!("{args:?}: expected exit 75 and one indexBuild object; got {:?}, stdout {stdout:?}, stderr {:?}", output.status.code(), String::from_utf8_lossy(&output.stderr)))
        }
    }).collect()
}

fn is_building_answer(root: &std::path::Path, answer: &serde_json::Value) -> bool {
    let root_text = root.display().to_string();
    match (answer["indexBuild"].as_str(), answer.get("queuePlace").and_then(serde_json::Value::as_u64)) {
        (Some("building"), None) => answer == &serde_json::json!({
            "indexBuild": "building",
            "root": root_text,
            "message": ::server_core::protocol::building_note::building_note(root),
        }),
        (Some("queued"), Some(place)) => answer == &serde_json::json!({
            "indexBuild": "queued",
            "root": root_text,
            "queuePlace": place,
            "message": ::server_core::protocol::queued_building_note(root, &::server_core::protocol::QueuedPlace { jobs_ahead: place as u32, cold_builds_ahead: 0 }),
        }),
        _ => false,
    }
}

#[test]
fn zit_queued_overlay_with_plain_index_answers_the_building_note() {
    let _slot = process_slot(false);
    let (repo, root) = crate::project_register_command::worktree("overlay-plain-file");
    let base = repo.repo();
    std::fs::write(base.join("src/auth.ts"), "export function util() {}\n").unwrap();
    {
        let server = Server::outside_root();
        let init = server.command(&base).args(["init", "-y"]).arg(&base).output().unwrap();
        assert!(init.status.success(), "init: {}", String::from_utf8_lossy(&init.stderr));
    }
    let parked = Repo::new("overlay-plain-parked");
    let parked_root = parked.repo();
    let server = Server::outside_root();
    let mut init = server.command(&parked_root).args(["init", "-y"]).arg(&parked_root)
        .env("CCTING_BUILDER_COLD_BUILD_DELAY_MS", "3600000")
        .stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        if ::host_lock::writer::read_writer_lock(&parked_root, ::host_lock::writer::REBUILD_LOCK_FILE)
            .is_some_and(|lock| lock.mode == "cold-build") { break; }
        assert!(Instant::now() < deadline, "cold build did not park");
        std::thread::sleep(Duration::from_millis(20));
    }
    ::builder::registry::register_project(&server.state, &root, &::builder::registry::RegisterOptions {
        kind: Some(::builder::registry::ProjectKind::Overlay),
        base: Some(base.display().to_string()),
        ..Default::default()
    }).unwrap();
    ::store::Store::open_writer(&::store::location::database_path(&root)).unwrap().close().unwrap();
    let note = ::server_core::protocol::building_note::building_note(&root);
    let rows: &[(&[&str], bool)] = &[
        (&["checkpoint"], false),
        (&["node", "util"], false),
        (&["explore", "util"], false),
        (&["checkpoint", "--json"], true),
        (&["callers", "util", "--json"], true),
    ];
    let failures: Vec<_> = rows.iter().filter_map(|(args, json)| {
        let output = server.command(&root).args(*args).output().unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        let good = if *json {
            output.status.code() == Some(75)
                && serde_json::from_str::<serde_json::Value>(&stdout).is_ok_and(|answer| is_building_answer(&root, &answer))
        } else {
            output.status.code() == Some(0) && stdout.contains(&note)
                && !stderr.contains("Checkpoint failed") && !stderr.contains("is not an overlay")
        };
        if good { None } else {
            Some(format!("{args:?}: expected building note{}; got {:?}, stdout {stdout:?}, stderr {stderr:?}",
                if *json { " JSON and exit 75" } else { " text and exit 0" }, output.status.code()))
        }
    }).collect();
    let mut failures = failures;
    for json in [false, true] {
        let mut command = server.command(&root);
        command.arg("status");
        if json { command.arg("--json"); }
        let output = command.output().unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        let shape = if json {
            serde_json::from_str::<serde_json::Value>(&stdout).is_ok_and(|answer| answer.get("indexBuild").is_none())
        } else {
            !stdout.contains(&note)
        };
        if output.status.code() != Some(0) || !shape || stderr.contains("is not an overlay") {
            failures.push(format!("status json={json}: expected the layer state, exit 0; got {:?}, stdout {stdout:?}, stderr {stderr:?}", output.status.code()));
        }
    }
    let _ = init.kill();
    init.wait().unwrap();
    assert!(failures.is_empty(), "queued overlay building-note assertions:\n{}", failures.join("\n"));
}

fn format_ten(root: &std::path::Path) {
    let path = ::store::location::database_path(root);
    ::store::Store::open_writer(&path).unwrap().close().unwrap();
    let db = rusqlite::Connection::open(&path).unwrap();
    assert_eq!(db.execute("UPDATE _storagekit_migrations SET version = 10 WHERE kit_id = 'tessera.store'", []).unwrap(), 1);
    drop(db);
    assert!(::store::Store::needs_rebuild(&path));
}

#[test]
fn zit_first_build_note_for_older_format_and_queued_sync() {
    let _slot = process_slot(false);
    let first = Repo::new("first-build-old-running");
    let queued = Repo::new("first-build-old-queued");
    let first_root = first.repo();
    let root = queued.repo();
    for path in [&first_root, &root] {
        std::fs::write(path.join("src/auth.ts"), "export function util() {}\n").unwrap();
        format_ten(path);
    }
    let server = Server::outside_root();
    let start = server.command(&first_root).arg("files").env("CCTING_BUILDER_COLD_BUILD_DELAY_MS", "3600000").output().unwrap();
    assert_eq!(start.status.code(), Some(0), "{}", String::from_utf8_lossy(&start.stderr));
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        if ::host_lock::writer::read_writer_lock(&first_root, ::host_lock::writer::REBUILD_LOCK_FILE)
            .is_some_and(|lock| lock.mode == "cold-build") { break; }
        assert!(Instant::now() < deadline, "older-format rebuild did not park");
        std::thread::sleep(Duration::from_millis(20));
    }
    let text = server.command(&root).arg("status").output().unwrap();
    let json = server.command(&root).args(["status", "--json"]).output().unwrap();
    let mut failures = older_format_status_failures(&root, text, json);
    if !::store::Store::needs_rebuild(&::store::location::database_path(&root)) {
        failures.push("status: the older-format index was deleted or rebuilt".to_string());
    }
    let sync = server.command(&root).arg("sync").arg(&root).output().unwrap();
    failures.extend(json_building_failures(&server, &root));
    let note = ::server_core::protocol::building_note::building_note(&root);
    let stdout = String::from_utf8(sync.stdout).unwrap();
    let stderr = String::from_utf8(sync.stderr).unwrap();
    if sync.status.code() != Some(0) || !stdout.contains(&note)
        || stderr.contains("Failed to sync") || stderr.contains("does not hold the root") {
        failures.push(format!("sync: expected exit 0 and building note, no sync error; got {:?}, stdout {stdout:?}, stderr {stderr:?}", sync.status.code()));
    }
    assert!(failures.is_empty(), "older-format status and building-note assertions:\n{}", failures.join("\n"));
}

#[test]
fn zit_first_build_note_during_rebuild_window() {
    let _slot = process_slot(false);
    let mut reports = Vec::new();
    let mut failed = false;
    for case in ["plain-deleted-stale", "plain-deleted-running", "plain-old-queued",
        "base-old-layer-current", "base-old-layer-absent", "base-old-layer-old", "base-current-layer-old"] {
        let (fixture, overlay) = crate::project_register_command::worktree(case);
        let base = fixture.repo();
        let layered = case.starts_with("base-");
        let root = if layered { &overlay } else { &base };
        std::fs::write(base.join("src/auth.ts"), "export function util() {}\n").unwrap();
        let server = Server::new(fixture.dir.join("state"));
        if layered {
            let init = server.command(&base).args(["init", "-y"]).arg(&base).output().unwrap();
            assert!(init.status.success(), "{case}: init: {init:?}");
            let register = server.command(&fixture.dir).args(["project", "register"]).arg(&overlay)
                .arg("--base").arg(&base).output().unwrap();
            assert!(register.status.success(), "{case}: register: {register:?}");
            let deadline = Instant::now() + Duration::from_secs(60);
            loop {
                let output = server.command(&fixture.dir).args(["checkpoint", "--json"]).arg(&overlay).output().unwrap();
                if output.status.success() { break; }
                assert_eq!(output.status.code(), Some(75), "{case}: initial layer: {output:?}");
                assert!(Instant::now() < deadline, "{case}: layer did not finish");
                std::thread::sleep(Duration::from_millis(20));
            }
            drop(server);
        } else {
            drop(server);
        }
        let server = Server::new(fixture.dir.join("state"));
        if layered {
            if case == "base-old-layer-absent" {
                std::fs::remove_file(::store::location::database_path(&overlay)).unwrap();
            }
            if case.ends_with("layer-old") {
                let db = rusqlite::Connection::open(::store::location::database_path(&overlay)).unwrap();
                assert_eq!(db.execute("UPDATE _storagekit_migrations SET version = 10 WHERE kit_id = 'tessera.store'", []).unwrap(), 1);
            }
        }
        if case.starts_with("base-old") || case.starts_with("plain-") {
            format_ten(&base);
        }
        if case == "plain-deleted-stale" {
            std::fs::remove_file(::store::location::database_path(&base)).unwrap();
            let lock = ::host_lock::writer::writer_pid_path(&base, ::host_lock::writer::REBUILD_LOCK_FILE);
            std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
            std::fs::write(lock, serde_json::json!({"pid": u32::MAX, "mode": "cold-build", "root": base}).to_string()).unwrap();
        }
        let blocker = Repo::new("rebuild-window-blocker");
        let parked = if case == "base-current-layer-old" || case == "plain-old-queued" { blocker.repo() } else { base.clone() };
        if case != "plain-deleted-stale" {
            let start = server.command(&parked).arg("files")
                .env("CCTING_BUILDER_COLD_BUILD_DELAY_MS", "3600000").output().unwrap();
            assert_eq!(start.status.code(), Some(0), "{case}: start: {start:?}");
            let deadline = Instant::now() + Duration::from_secs(60);
            loop {
                if ::host_lock::writer::read_writer_lock(&parked, ::host_lock::writer::REBUILD_LOCK_FILE)
                    .is_some_and(|lock| lock.mode == "cold-build") { break; }
                assert!(Instant::now() < deadline, "{case}: cold build did not park");
                std::thread::sleep(Duration::from_millis(20));
            }
            if case.starts_with("base-old") || case == "plain-deleted-running" {
                std::fs::remove_file(::store::location::database_path(&base)).unwrap();
            }
        }
        let layer = ::builder::registry::project_layer_of(&server.state, &overlay);
        let mut answers = Vec::new();
        for args in [&["checkpoint", "--json"][..], &["status", "--json"],
            &["affected", "src/auth.ts", "--json"], &["explore", "util", "--json"]] {
            let mut command = server.command(root);
            command.args(args);
            if args[0] == "checkpoint" { command.arg(root); }
            let output = command.output().unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            let older_on_disk = matches!(case, "plain-old-queued" | "base-current-layer-old" | "base-old-layer-old");
            let good = if args[0] == "status" && older_on_disk {
                output.status.code() == Some(0)
                    && serde_json::from_str::<serde_json::Value>(&stdout).is_ok_and(|answer| answer["indexJob"] == "olderFormat")
            } else {
                output.status.code() == Some(75)
                && serde_json::from_str::<serde_json::Value>(&stdout).is_ok_and(|answer| {
                    let Some(object) = answer.as_object() else { return false; };
                    let shape = match answer["indexBuild"].as_str() {
                        Some("building") => object.len() == 3,
                        Some("queued") => object.len() == 4 && answer["queuePlace"].as_u64().is_some(),
                        _ => false,
                    };
                    shape && answer["root"].as_str() == root.to_str()
                        && answer["message"].as_str().is_some_and(|message| !message.is_empty())
                })
            };
            failed |= !good;
            answers.push(format!("{args:?}: {} exit {:?}, stdout {stdout:?}, stderr {:?}",
                if good { "GREEN" } else { "RED" }, output.status.code(), String::from_utf8_lossy(&output.stderr)));
        }
        reports.push(format!("{case} layer={layer:?}:\n{}", answers.join("\n")));
    }
    assert!(!failed, "rebuild-window answers:\n{}", reports.join("\n"));
}

fn older_format_status_failures(root: &std::path::Path, text: std::process::Output, json: std::process::Output) -> Vec<String> {
    let mut failures = Vec::new();
    let note = ::server_core::protocol::building_note::building_note(root);
    let stdout = String::from_utf8(text.stdout).unwrap();
    if text.status.code() != Some(0) || !stdout.contains("older format: rebuilt on the next open")
        || stdout.contains(&note) || stdout.contains(" ahead") || stdout.contains("Files:") {
        failures.push(format!("status: expected exit 0 and the older-format line with no building note, queue place or counts; got {:?}, stdout {stdout:?}, stderr {:?}", text.status.code(), String::from_utf8_lossy(&text.stderr)));
    }
    let stdout = String::from_utf8(json.stdout).unwrap();
    let answer = serde_json::from_str::<serde_json::Value>(stdout.trim()).unwrap_or_default();
    let quiet = ["indexBuild", "queuePlace", "indexSync", "layerBuild", "fileCount", "nodeCount"].iter().all(|key| answer.get(key).is_none());
    if json.status.code() != Some(0) || answer["indexJob"] != "olderFormat" || !quiet {
        failures.push(format!("status --json: expected exit 0 and indexJob olderFormat with no build, queue place or counts; got {:?}, stdout {stdout:?}, stderr {:?}", json.status.code(), String::from_utf8_lossy(&json.stderr)));
    }
    failures
}
