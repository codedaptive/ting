// codechi:test zit
use crate::cli_server::Server;
use crate::first_build_note::format_ten;
use crate::process_slot::process_slot;
use crate::project_register_command::worktree;
use crate::repo::Repo;
use ::host_lock::writer::{read_writer_lock, writer_pid_path, REBUILD_LOCK_FILE};
use ::store::location::{database_path, is_initialized_in};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

struct Window {
    server: Server,
    root: PathBuf,
    _fixture: Repo,
}

fn prepare_layer(case: &str, fixture: &Repo, overlay: &Path) {
    let base = fixture.repo();
    use ::shared::test_repo::git;
    git(&base, &["branch", "-M", "main"]);
    git(&base, &["config", "ccvcslib.trunk", "main"]);
    git(overlay, &["checkout", "-q", "-b", "zone"]);
    git(overlay, &["config", "branch.zone.ccvcslibparent", "main"]);
    let state = fixture.dir.join("state");
    let server = Server::new(state.clone());
    let init = server.command(overlay).args(["init", "-y"]).arg(overlay).output().unwrap();
    assert!(init.status.success(), "{case}: init: {init:?}");
    drop(server);
    let view = ::store::registry::Registry::open(&state).unwrap().read().unwrap();
    let own = &view.own_layers[0];
    let generation = own.generations.iter().find(|g| Some(g.generation) == own.current_generation).unwrap();
    let graph = view.graphs.iter().find(|g| g.identity.as_ref().is_some_and(|id| generation.pins.contains(id))).unwrap();
    downgrade(&graph.file);
    if case == "base-old-layer-absent" {
        std::fs::remove_file(&generation.file).unwrap();
    } else if case.ends_with("layer-old") {
        downgrade(&generation.file);
    }
}

fn downgrade(file: &Path) {
    // Replace the sealed fixture database with an older-format copy.
    let copy = file.with_extension("old");
    std::fs::write(&copy, std::fs::read(file).unwrap()).unwrap();
    let db = rusqlite::Connection::open(&copy).unwrap();
    assert_eq!(db.execute("UPDATE _storagekit_migrations SET version = 10 WHERE kit_id = ?1", [::store::schema::STORE_KIT_ID]).unwrap(), 1);
    drop(db);
    std::fs::set_permissions(&copy, file.metadata().unwrap().permissions()).unwrap();
    std::fs::rename(copy, file).unwrap();
}

fn park_build(server: &Server, parked: &Path, case: &str) {
    let start = server.command(parked).arg("files")
        .env("CCTING_BUILDER_COLD_BUILD_DELAY_MS", "3600000").output().unwrap();
    assert_eq!(start.status.code(), Some(0), "{case}: start: {start:?}");
    let deadline = Instant::now() + Duration::from_secs(60);
    while !read_writer_lock(parked, REBUILD_LOCK_FILE).is_some_and(|lock| lock.mode == "cold-build") {
        assert!(Instant::now() < deadline, "{case}: cold build did not park");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn setup(case: &str) -> Window {
    let (fixture, overlay) = worktree(case);
    let base = fixture.repo();
    std::fs::write(base.join("src/auth.ts"), "export function util() {}\n").unwrap();
    let root = if case.starts_with("base-") {
        prepare_layer(case, &fixture, &overlay);
        overlay
    } else {
        base.clone()
    };
    format_ten(&base);
    let server = Server::new(fixture.dir.join("state"));
    match case {
        "plain-deleted-stale" | "prompt-deleted-stale" => {
            std::fs::remove_file(database_path(&base)).unwrap();
            let lock = writer_pid_path(&base, REBUILD_LOCK_FILE);
            std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
            std::fs::write(lock, json!({"pid": u32::MAX, "mode": "cold-build", "root": base}).to_string()).unwrap();
        }
        "plain-old" => {}
        _ => {
            park_build(&server, &base, case);
            std::fs::remove_file(database_path(&base)).unwrap();
        }
    }
    Window { server, root, _fixture: fixture }
}

fn assert_mcp_building(window: &Window) {
    let root = window.root.to_str().unwrap();
    let mut child = window.server.command(&window.root).args(["serve", "--mcp"])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut replies = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut request = |message: Value| {
        writeln!(input, "{message}").unwrap();
        serde_json::from_str::<Value>(&replies.next().unwrap().unwrap()).unwrap()
    };
    let init = request(json!({"jsonrpc":"2.0", "id":0, "method":"initialize", "params":{}}));
    assert_eq!(init["result"]["serverInfo"]["name"], "ccting", "{init}");
    let mut explore = crate::call(1, root);
    explore["params"]["arguments"]["query"] = "util".into();
    let reply = request(explore);
    drop(input);
    assert!(child.wait().unwrap().success());
    let text = crate::text(&reply);
    assert!(text.contains("Ting is building the index for"), "{reply}");
    assert!(text.contains(root), "{reply}");
    assert!(!text.contains("not initialized"), "{reply}");
}

fn wait_for_rebuild(root: &Path, source: &str) {
    let deadline = Instant::now() + Duration::from_secs(60);
    while !is_initialized_in(root, None) {
        assert!(Instant::now() < deadline, "{source} did not queue the owed rebuild: {root:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn zit_prompt_hook_alone_queues_owed_rebuild_silently() {
    let _slot = process_slot(false);
    let window = setup("prompt-deleted-stale");
    assert!(!is_initialized_in(&window.root, None));
    let mut child = window.server.command(&window.root).arg("prompt-hook")
        .env_remove("CCTING_NO_PROMPT_HOOK").env_remove("CCTING_PROMPT_HOOK")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().unwrap();
    let payload = json!({"prompt": "how does util work?", "cwd": window.root});
    write!(child.stdin.take().unwrap(), "{payload}").unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert!(!String::from_utf8_lossy(&output.stderr).contains("not initialized"), "{output:?}");
    wait_for_rebuild(&window.root, "prompt-hook");
}

fn building_json(answer: &Value, root: &Path, layer: bool) -> bool {
    let Some(object) = answer.as_object() else { return false; };
    let shape = match answer["indexBuild"].as_str() {
        Some("building") => object.len() == 3,
        Some("queued") => layer && object.len() == 4 && answer["queuePlace"].as_u64().is_some(),
        _ => false,
    };
    shape && answer["root"].as_str() == root.to_str()
        && answer["message"].as_str().is_some_and(|message| !message.is_empty())
}

fn layer_build_json(answer: &Value) -> bool {
    match answer["layerBuild"]["state"].as_str() {
        Some("queued") => answer["layerBuild"]["queuePlace"].is_u64(),
        Some("running") => true,
        _ => false,
    }
}

fn check_answer(window: &Window, case: &str, args: &[&str]) -> (bool, String) {
    let mut command = window.server.command(&window.root);
    command.args(args);
    if args[0] == "checkpoint" { command.arg(&window.root); }
    match case {
        "plain-deleted-stale" => { command.env("CCTING_BUILDER_COLD_BUILD_DELAY_MS", "5000"); }
        "plain-old" => { command.env("CCTING_BUILDER_COLD_BUILD_DELAY_MS", "3600000"); }
        _ => {}
    }
    let output = command.output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let answer = serde_json::from_slice::<Value>(&output.stdout);
    let good = if args[0] == "explore" {
        let note = format!("Ting is building the index for {}", window.root.display());
        output.status.code() == Some(0) && stdout.contains(&note)
            && !String::from_utf8_lossy(&output.stderr).contains("not initialized")
    } else if args[0] == "status" && case.starts_with("base-") {
        output.status.code() == Some(0) && answer.is_ok_and(|value| layer_build_json(&value))
    } else {
        output.status.code() == Some(75) && answer.is_ok_and(|value| building_json(&value, &window.root, case.starts_with("base-")))
    };
    let result = if good { "GREEN" } else { "RED" };
    (good, format!("{args:?}: {result} {output:?}"))
}

#[test]
fn zit_first_build_note_during_rebuild_window() {
    let _slot = process_slot(false);
    let mut reports = Vec::new();
    let mut failed = false;
    for case in ["plain-deleted-stale", "plain-deleted-running", "plain-old",
        "base-old-layer-current", "base-old-layer-absent", "base-old-layer-old"] {
        let window = setup(case);
        let mut answers = Vec::new();
        for args in [&["checkpoint", "--json"][..], &["status", "--json"],
            &["affected", "src/auth.ts", "--json"], &["explore", "util"]] {
            let (good, report) = check_answer(&window, case, args);
            failed |= !good;
            answers.push(report);
        }
        if case == "plain-deleted-running" {
            assert_mcp_building(&window);
        }
        if case == "plain-deleted-stale" {
            wait_for_rebuild(&window.root, case);
        }
        let layer = ::builder::registry::project_layer_of(&window.server.state, &window.root);
        reports.push(format!("{case} layer={layer:?}:\n{}", answers.join("\n")));
    }
    assert!(!failed, "rebuild-window answers:\n{}", reports.join("\n"));
}
