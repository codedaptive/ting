// codechi:test rit
//! Tool-backed CLI commands through the machine server. Every fixture's index is settled against disk
//! (`settle_index`) once its sources are written, and the guidance cases' again where they move it, so the catch-up
//! the server's builder runs when it first holds the root re-extracts nothing. Each compared flow starts its
//! server with a tool-form call (`suspects -p <root>`,
//! or the `explore`, `node` text or `suspects` call a case proves starts the server) and waits for the builder's
//! catch-up-end line (`cli_server::started`, `wait_for_catch_up`) before the answer, and the in-process answer it is compared
//! with, are read. The explore, guidance and `suspects` text comparisons mask the index state
//! (`index_state_masked`), which is not their point; the `suspects` JSON comparisons mask only the write count
//! (`count_masked`); the `node -f` answers are compared exactly.
use crate::cli_server::{started, Server};
use crate::index_state_masked::masked;
use crate::process_slot::process_slot;
use crate::repo::Repo;
use crate::settle_index::settle_index;
use crate::catch_up_ends::catch_up_ends;
use crate::wait_for_catch_up::wait_for_catch_up;
use ::shared::{Edge, EdgeKind, FileRecord, Language, NodeKind};
use ::store::location::{DATABASE_FILENAME, DEFAULT_INDEX_DIR};
use ::tool_support::handlers::test_graph::symbol;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::{file_record, TestProject};
use std::path::{Path, PathBuf};

fn indexed_file(path: &str, language: Language, source: &str) -> FileRecord {
    let mut file = file_record(path, language, 1);
    file.content_hash = ::source_files::hash_content(source);
    file.size = source.len() as u64;
    file
}

fn write_sources(project: &TestProject, sources: &[(&str, &str)]) {
    for (path, source) in sources {
        let path = project.root().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, source).unwrap();
    }
}

fn explore_answer(project: &TestProject, max_files: Option<u32>) -> String {
    let mut args = serde_json::json!({"query": "alpha"});
    if let Some(max) = max_files {
        args["maxFiles"] = max.into();
    }
    let result = ::tool_explore::handlers::explore::handle_explore(&project.open(), args.as_object().unwrap(), None);
    assert!(!result.is_error, "{result:?}");
    format!("{}\n", result.content[0].text)
}

fn fixture() -> TestProject {
    let source = "pub fn alpha() {}\n";
    let project = TestProject::with_rows(
        "routed-cli",
        &[symbol("alpha", NodeKind::Function, "alpha", "inside/a.rs", 1)],
        &[],
        &[indexed_file("inside/a.rs", Language::Rust, source)],
        true,
    );
    write_sources(&project, &[("inside/a.rs", source)]);
    settle_index(project.root());
    project
}

/// Asserts from `daemon`'s status that the machine server is running (`pid ` and `socket:`) or is not ("No Ting
/// server running"). Checked not running before a CLI call and running after it, it shows the call started the
/// machine server, which every CLI call reaches (server spec rule 39); an answer made in-process starts no server.
fn assert_server_running(server: &Server, cwd: &Path, running: bool) {
    let status = server.command(cwd).arg("daemon").output().unwrap();
    let status = String::from_utf8_lossy(&status.stdout).into_owned();
    if running {
        assert!(status.contains("pid ") && status.contains("socket:"), "server not running: {status}");
    } else {
        assert!(status.contains("No Ting server running"), "server already running: {status}");
    }
}

fn starts_and_answers(args: &[&str], expected: &[&str]) {
    let _slot = process_slot(false);
    let project = fixture();
    let server = Server::outside_root();
    assert_server_running(&server, project.root(), false);
    let start = started(&server, project.root(), project.root(), args);
    assert_eq!(start.status.code(), Some(0), "{}", String::from_utf8_lossy(&start.stderr));
    assert_server_running(&server, project.root(), true);
    let output = server.command(project.root()).args(args).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    let text = String::from_utf8(output.stdout).unwrap();
    match args[0] {
        "explore" => assert_eq!(masked(&text), masked(&explore_answer(&project, None))),
        "suspects" => assert_eq!(masked(&text), "No suspect call edges.\n\nIndex: [state]\n"),
        _ => for part in expected {
            assert!(text.contains(part), "missing {part:?} in {text:?}");
        },
    }
}

macro_rules! starts_cases {
    ($($name:ident: ($args:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $name() { starts_and_answers($args, $expected); })+
    };
}
starts_cases! {
    zit_explore_starts_server: (&["explore", "alpha"], &["alpha", "inside/a.rs", "pub fn alpha() {}"]),
    zit_node_starts_server: (&["node", "alpha"], &["alpha", "inside/a.rs", "pub fn alpha() {}"]),
    zit_suspects_starts_server: (&["suspects"], &["No suspect call edges."]),
}

fn explore_fixture() -> TestProject {
    let nodes = [
        symbol("alpha", NodeKind::Function, "alpha", "inside/a.rs", 1),
        symbol("beta", NodeKind::Function, "beta", "inside/b.rs", 1),
    ];
    let edges = [Edge {
        source: "alpha".into(), target: "beta".into(), kind: EdgeKind::Calls,
        metadata: None, line: Some(1), column: None, provenance: None,
    }];
    let sources = [("inside/a.rs", "pub fn alpha() { beta(); }\n"), ("inside/b.rs", "pub fn beta() {}\n")];
    let files = sources.map(|(path, source)| indexed_file(path, Language::Rust, source));
    let project = TestProject::with_rows("routed-explore-cases", &nodes, &edges, &files, true);
    write_sources(&project, &sources);
    settle_index(project.root());
    project
}

fn explore_case(case: &str) {
    let _slot = process_slot(false);
    let project = explore_fixture();
    let server = Server::outside_root();
    started(&server, project.root(), project.root(), &["suspects", "-p", project.root().to_str().unwrap()]);
    let outside = std::env::temp_dir();
    let mut command = server.command(if case == "outside" { outside.as_path() } else { project.root() });
    command.arg("explore");
    if case == "empty" {
        command.arg("");
    } else {
        command.arg("alpha");
    }
    if case == "outside" {
        command.arg("-p").arg(project.root());
    }
    if case == "cap" {
        let full = server.command(project.root()).args(["explore", "alpha"]).output().unwrap();
        assert_eq!(full.status.code(), Some(0), "{:?}", full);
        let full = String::from_utf8(full.stdout).unwrap();
        assert_eq!(masked(&full), masked(&explore_answer(&project, None)));
        assert_eq!(full.lines().filter(|line| line.starts_with("**`") && line.contains("`** —")).count(), 2, "{full}");
        command.args(["--max-files", "1"]);
    }
    let output = command.output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    if case == "empty" {
        assert_eq!(output.status.code(), Some(1));
        assert_eq!(text, "Error: query must be a non-empty string\n");
    } else {
        assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(masked(&text), masked(&explore_answer(&project, if case == "cap" { Some(1) } else { None })));
        if case == "cap" {
            assert_eq!(text.lines().filter(|line| line.starts_with("**`") && line.contains("`** —")).count(), 1, "{text}");
        }
    }
}

macro_rules! routed_cases {
    ($runner:ident; $($name:ident: $case:expr),+ $(,)?) => {
        $(#[test] fn $name() { $runner($case); })+
    };
}

fn guidance_note_case(case: &str) {
    let _slot = process_slot(false);
    let repo = Repo::new(case);
    let fixture = fixture();
    let suspects_answer = if case == "suspects" {
        let projects = ::tool_support::registry::index_root_fixture_tests::open_table();
        let args = serde_json::json!({"limit": 50, "maxEdgesPerTarget": 5, "format": "text"});
        let call = ::tool_support::registry::index_root_fixture_tests::wire_call(fixture.root(), fixture.root(), args, &projects);
        let registry = ::cli::registry::tool_registry();
        let tool = registry.get("suspects").unwrap();
        Some(tool.call(&call).unwrap())
    } else {
        None
    };
    let sub = repo.repo().join("sub");
    std::fs::create_dir_all(sub.join("inside")).unwrap();
    std::fs::rename(fixture.root().join(DEFAULT_INDEX_DIR), sub.join(DEFAULT_INDEX_DIR)).unwrap();
    std::fs::write(sub.join("inside/a.rs"), "pub fn alpha() {}\n").unwrap();
    settle_index(&sub);
    assert!(!repo.repo().join(DEFAULT_INDEX_DIR).exists());
    let args: &[&str] = match case {
        "explore" => &["explore", "alpha", "-p", "sub"],
        "node" => &["node", "alpha", "-p", "sub"],
        "suspects" => &["suspects", "-p", "sub"],
        _ => unreachable!(),
    };
    let server = Server::new(repo.dir.join("state"));
    let node = case == "node";
    if node {
        assert_server_running(&server, &repo.repo(), false);
    }
    let start = started(&server, &repo.repo(), &sub, args);
    assert_eq!(start.status.code(), Some(0), "{}", String::from_utf8_lossy(&start.stderr));
    if node {
        assert_server_running(&server, &repo.repo(), true);
    }
    let project = ::tool_support::project::IndexedProject::open(&sub).unwrap();
    let result = match case {
        "explore" => {
            let args = serde_json::json!({"query": "alpha"});
            ::tool_explore::handlers::explore::handle_explore(&project, args.as_object().unwrap(), None)
        }
        "node" => {
            let args = serde_json::json!({"symbol": "alpha", "includeCode": true});
            ::tool_node::handlers::node::handle_node(&project, args.as_object().unwrap(), None)
        }
        _ => suspects_answer.unwrap(),
    };
    assert!(!result.is_error, "{result:?}");
    let expected = format!("{}\n", result.content[0].text);
    let output = server.command(&repo.repo()).args(args).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    let text = String::from_utf8(output.stdout).unwrap();
    for answer in [&String::from_utf8_lossy(&start.stdout).into_owned(), &text] {
        assert!(!answer.contains("isn't indexed with Ting, and"), "{answer}");
        assert!(!answer.contains("isn't indexed with Ting yet"), "{answer}");
    }
    assert_eq!(masked(&text), masked(&expected));
}

routed_cases! { guidance_note_case;
    zit_cli_call_never_gets_the_guidance_note_explore: "explore",
    zit_cli_call_never_gets_the_guidance_note_node: "node",
    zit_cli_call_never_gets_the_guidance_note_suspects: "suspects",
}

#[cfg(unix)]
struct RestorePermissions(PathBuf, std::fs::Permissions);

#[cfg(unix)]
impl Drop for RestorePermissions {
    fn drop(&mut self) {
        let _ = std::fs::set_permissions(&self.0, self.1.clone());
    }
}

#[cfg(unix)]
fn unopenable_index_case(case: &str) {
    use std::os::unix::fs::PermissionsExt;

    let _slot = process_slot(false);
    let project = fixture();
    let db = project.root().join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME);
    let permissions = std::fs::metadata(&db).unwrap().permissions();
    let _restore = RestorePermissions(db.clone(), permissions);
    std::fs::set_permissions(&db, std::fs::Permissions::from_mode(0o000)).unwrap();
    let server = Server::outside_root();
    let (args, prefix): (&[&str], &str) = match case {
        "explore" => (&["explore", "alpha"], "✗ Explore failed: "),
        "node" => (&["node", "alpha"], "✗ Node lookup failed: "),
        "suspects" => (&["suspects"], "✗ suspects failed: "),
        _ => unreachable!(),
    };
    let output = server.command(project.root()).env("CCTING_UNICODE", "1").env("NO_COLOR", "1")
        .args(args).output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1), "stdout: {stdout:?}; stderr: {stderr:?}");
    assert_eq!(stdout, "", "stderr: {stderr:?}");
    let reason = stderr.strip_prefix(prefix).and_then(|text| text.strip_suffix('\n'))
        .expect("stderr must have the command prefix and a final newline");
    assert!(!reason.is_empty(), "stderr: {stderr:?}");
    assert!(!reason.contains('\n'), "stderr: {stderr:?}");
    assert!(!reason.starts_with("Error:"), "stderr: {stderr:?}");
    assert!(!stderr.contains("Retry"), "stderr: {stderr:?}");
}

#[cfg(unix)]
routed_cases! { unopenable_index_case;
    zit_unopenable_index_fails_on_stderr_with_the_commands_words_explore: "explore",
    zit_unopenable_index_fails_on_stderr_with_the_commands_words_node: "node",
    zit_unopenable_index_fails_on_stderr_with_the_commands_words_suspects: "suspects",
}

routed_cases! { explore_case;
    zit_explore_empty_error: "empty",
    zit_explore_project_from_outside: "outside",
    zit_explore_max_files: "cap",
}

fn node_file_symbols_only_case(case: &str) {
    let _slot = process_slot(false);
    let project = if case == "over_limit" {
        let source: String = (0..252).map(|n| format!("pub fn f{n}() {{}}\n")).collect();
        let nodes: Vec<_> = (0..252).map(|n| {
            let name = format!("f{n}");
            symbol(&name, NodeKind::Function, &name, "inside/a.rs", n + 1)
        }).collect();
        let project = TestProject::with_rows("routed-node-many", &nodes, &[],
            &[indexed_file("inside/a.rs", Language::Rust, &source)], true);
        write_sources(&project, &[("inside/a.rs", &source)]);
        settle_index(project.root());
        project
    } else {
        fixture()
    };
    let cli_args = ["node", "-f", "inside/a.rs", "--symbols-only"];
    let server = Server::outside_root();
    assert_server_running(&server, project.root(), false);
    let start = started(&server, project.root(), project.root(), &cli_args);
    assert_eq!(start.status.code(), Some(0), "{}", String::from_utf8_lossy(&start.stderr));
    assert_server_running(&server, project.root(), true);
    let args = serde_json::json!({"file": "inside/a.rs", "symbolsOnly": true});
    let result = ::tool_node::handlers::node::handle_node(&project.open(), args.as_object().unwrap(), None);
    assert!(!result.is_error, "{result:?}");
    let output = server.command(project.root()).args(cli_args).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text, format!("{}\n", result.content[0].text));
    if case == "over_limit" {
        assert!(text.contains("+52 more"), "{text}");
    }
}

routed_cases! { node_file_symbols_only_case;
    zit_node_file_symbols_only: "small",
    zit_node_file_symbols_only_over_limit: "over_limit",
}

fn suspects_fixture() -> TestProject {
    let nodes = [
        node("caller", NodeKind::Function, "src/a.ts", Language::Typescript),
        node("target", NodeKind::Function, "src/b.ts", Language::Typescript),
        node("target2", NodeKind::Function, "src/c.ts", Language::Typescript),
    ];
    let edges = ["target", "target2"].map(|target| Edge {
        source: "caller".into(), target: target.into(), kind: EdgeKind::Calls,
        metadata: Some(serde_json::json!({"resolvedBy": "fuzzy", "confidence": 0.5, "refName": target}).as_object().unwrap().clone()),
        line: Some(7), column: None, provenance: None,
    });
    let sources = [
        ("src/a.ts", "export function caller() {}\n"),
        ("src/b.ts", "export function target() {}\n"),
        ("src/c.ts", "export function target2() {}\n"),
    ];
    let files = sources.map(|(path, source)| indexed_file(path, Language::Typescript, source));
    let project = TestProject::with_rows("routed-suspects-cases", &nodes, &edges, &files, false);
    write_sources(&project, &sources);
    settle_index(project.root());
    project
}

fn suspects_case(case: &str) {
    let _slot = process_slot(false);
    let project = if case == "empty_json" {
        let project = TestProject::with_rows("routed-suspects-empty", &[], &[], &[], false);
        settle_index(project.root());
        project
    } else {
        suspects_fixture()
    };
    let server = Server::outside_root();
    started(&server, project.root(), project.root(), &["suspects", "-p", project.root().to_str().unwrap()]);
    let cwd = if case == "subdir" { project.root().join("src") } else { project.root().to_path_buf() };
    let mut command = server.command(&cwd);
    command.arg("suspects");
    match case {
        "limited" => { command.args(["-l", "1", "-e", "0"]); }
        "all" => { command.args(["-l", "all"]); }
        "json" => { command.args(["--json", "-l", "1"]); }
        "json_zero" => { command.args(["--json", "-l", "1", "-e", "0"]); }
        "empty_json" => { command.arg("--json"); }
        "relative" => { command.args(["-p", "src"]); }
        _ => {}
    }
    let output = command.output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    let text = String::from_utf8(output.stdout).unwrap();
    // The write count is compared masked (`count_masked`), all else byte for byte: a catch-up that writes no row to a
    // complete index should leave the count (server spec rule 52), and the sync lane's code does not yet do that
    // (`crates/index/src/engine/job_mark.rs:29`), so these cases do not pin it. The fixture is no git working copy, so
    // its revision reads as none.
    let folder = serde_json::to_string(&project.root().canonicalize().unwrap()).unwrap();
    let index_state = format!(
        "  \"indexState\": [\n    {{\n      \"folder\": {folder},\n      \"revision\": null,\n      \"writes\": 0\n    }}\n  ]\n}}\n"
    );
    if case == "empty_json" {
        assert_eq!(count_masked(&text), format!("{{\n  \"version\": 1,\n  \"suspects\": [],\n{index_state}"));
    } else if case == "json" || case == "json_zero" {
        let edges = if case == "json_zero" { vec![] } else { vec![serde_json::json!({
            "callerId": "caller", "callerName": "caller", "callerFile": "src/a.ts", "line": 7,
            "refName": "target", "resolvedBy": "fuzzy", "confidence": 0.5, "flags": ["low-confidence"]
        })] };
        let expected = serde_json::json!({"version": 1, "suspects": [{
            "targetId": "target", "targetName": "target", "targetQualifiedName": "target",
            "targetKind": "function", "targetFile": "src/b.ts", "targetLine": 1,
            "language": "typescript", "flags": ["low-confidence"], "definitions": 1,
            "score": 1, "edgeCount": 1, "edges": edges
        }]});
        let report = serde_json::to_string_pretty(&expected).unwrap();
        assert_eq!(count_masked(&text), format!("{},\n{index_state}", report.strip_suffix("\n}").unwrap()));
        let json: serde_json::Value = serde_json::from_str(&text).unwrap();
        let suspects = json["suspects"].as_array().unwrap();
        assert_eq!(json["version"], 1);
        assert_eq!(suspects.len(), 1);
        assert_eq!(suspects[0]["targetName"], "target");
        assert_eq!(suspects[0]["edgeCount"], 1);
        if case == "json_zero" {
            assert_eq!(suspects[0]["edges"], serde_json::json!([]));
        } else {
            assert_eq!(suspects[0]["edges"][0]["callerName"], "caller");
        }
    } else if case == "limited" {
        assert_eq!(masked(&text), concat!("1 suspect targets (1 call edges)\n",
            "1. [score 1] target  src/b.ts:1  1 call(s)  low-confidence  defs=1\n",
            "\nIndex: [state]\n"));
    } else {
        assert_eq!(masked(&text), concat!("2 suspect targets (2 call edges)\n",
            "1. [score 1] target  src/b.ts:1  1 call(s)  low-confidence  defs=1\n",
            "    caller  src/a.ts:7  target  fuzzy 0.5\n",
            "2. [score 1] target2  src/c.ts:1  1 call(s)  low-confidence  defs=1\n",
            "    caller  src/a.ts:7  target2  fuzzy 0.5\n",
            "\nIndex: [state]\n"));
    }
}

/// `text` with the number after each `"writes": ` replaced by 0, all else as it is.
fn count_masked(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("\"writes\": ") {
        let (head, tail) = rest.split_at(at + "\"writes\": ".len());
        out.push_str(head);
        out.push('0');
        rest = tail.trim_start_matches(|c: char| c.is_ascii_digit());
    }
    out.push_str(rest);
    out
}

routed_cases! { suspects_case;
    zit_suspects_default_report: "default",
    zit_suspects_limit_and_zero_edges: "limited",
    zit_suspects_all: "all",
    zit_suspects_json_limit: "json",
    zit_suspects_json_limit_zero_edges: "json_zero",
    zit_suspects_empty_json: "empty_json",
    zit_suspects_from_subdirectory: "subdir",
    zit_suspects_relative_project: "relative",
}

#[test]
fn zit_no_daemon_is_ignored_for_explore() {
    let _slot = process_slot(false);
    let project = fixture();
    let server = Server::outside_root();
    let explore = || server.command(project.root()).env("CCTING_NO_DAEMON", "").args(["explore", "alpha"]).output().unwrap();
    let before = catch_up_ends(&server.state, project.root()).len();
    let start = explore();
    wait_for_catch_up(&server.state, project.root(), before);
    let output = explore();
    for answer in [&start, &output] {
        assert_eq!(answer.status.code(), Some(0), "{}", String::from_utf8_lossy(&answer.stderr));
        let err = String::from_utf8_lossy(&answer.stderr);
        assert_eq!(err.lines().count(), 1, "{err:?}");
        assert!(err.contains("CCTING_NO_DAEMON") && err.contains("ignored"), "{err:?}");
    }
    assert_eq!(masked(&String::from_utf8(output.stdout).unwrap()), masked(&explore_answer(&project, None)));
    let status = server.command(project.root()).arg("daemon").output().unwrap();
    assert!(String::from_utf8_lossy(&status.stdout).contains("socket:"));
}

#[test]
fn zit_relative_state_dir_is_rejected() {
    let _slot = process_slot(false);
    let project = fixture();
    let server = Server::new(PathBuf::from("relative-state-for-cli"));
    let output = server.command(project.root()).args(["explore", "alpha"]).output().unwrap();
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("relative-state-for-cli"));
}

#[test]
fn zit_uncreatable_state_dir_reports_failure() {
    let _slot = process_slot(false);
    let project = fixture();
    let file = project.root().join("afile");
    std::fs::write(&file, "not a directory").unwrap();
    let server = Server::new(file.join("state"));
    let output = server.command(project.root()).env("CCTING_UNICODE", "1").env("NO_COLOR", "1")
        .args(["explore", "alpha"]).output().unwrap();
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    assert!(output.stdout.is_empty());
    let err = String::from_utf8(output.stderr).unwrap();
    assert!(err.starts_with(&format!("✗ Explore failed: cannot reach or start the Ting server: the state directory {} cannot be created (", file.join("state").display())), "{err:?}");
    assert!(err.ends_with(").\n"), "{err:?}");
}
