// codechi:test rit
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::index_state_masked::{masked, masked_json};
use crate::settle_index::settle_index;
use ::cli_support::UNICODE_GLYPHS;
use ::shared::{Edge, Language, Node, NodeKind};
use ::tool_support::folder::{outside_folder_text, PARTIAL_INDEX_SIGN};
use ::tool_support::handlers::test_graph::symbol;
use ::tool_support::project::test_project::{file_record, TestProject};
use serde_json::{json, Value};

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .current_dir(root)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn project() -> TestProject {
    project_with_source("pub fn alpha() {}\n", false, false, &[symbol("alpha", NodeKind::Function, "alpha", "inside/a.rs", 1)], &[])
}

fn shape_project() -> TestProject {
    project_with_source(
        "pub trait Shape {}\npub struct Square;\nimpl Shape for Square {}\n",
        false,
        false,
        &[
            symbol("shape", NodeKind::Trait, "Shape", "inside/a.rs", 1),
            symbol("square", NodeKind::Struct, "Square", "inside/a.rs", 2),
        ],
        &[serde_json::from_value(serde_json::json!({"source": "square", "target": "shape", "kind": "implements"})).unwrap()],
    )
}

fn project_with_source(source: &str, indexed_source: bool, routed: bool, nodes: &[Node], edges: &[Edge]) -> TestProject {
    let mut file = file_record("inside/a.rs", Language::Rust, nodes.len() as u32);
    if indexed_source {
        file.content_hash = ::source_files::hash_content(source);
        file.size = source.len() as u64;
    }
    let mut files = vec![file];
    if routed {
        // The server catches up held roots, so both file records must match disk.
        let source = "pub fn beta() {}\n";
        let mut file = file_record("outside/b.rs", Language::Rust, 0);
        file.content_hash = ::source_files::hash_content(source);
        file.size = source.len() as u64;
        files.push(file);
    }
    let project = TestProject::with_rows("cli-partial", nodes, edges, &files, true);
    git(project.root(), &["init", "-q"]);
    for (path, text) in [
        ("inside/a.rs", source),
        ("outside/b.rs", "pub fn beta() {}\n"),
    ] {
        let file = project.root().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    git(project.root(), &["add", "inside/a.rs", "outside/b.rs"]);
    git(
        project.root(),
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "fixture",
        ],
    );
    if !routed {
        // Tracked but not on disk: git still lists it, so a sparse checkout calls it outside the folder, while a full
        // checkout's catch-up finds no file to add, as the full-mode outside cases expect it unindexed.
        std::fs::remove_file(project.root().join("outside/b.rs")).unwrap();
    }
    settle_index(project.root());
    project
}

#[derive(Debug)]
struct Answer {
    code: i32,
    out: String,
    err: String,
}

/// `command` with `args` and `-p <root>`, run as the built binary from `root`, so a machine server answers it. A
/// `suspects -p <root>` call, a tool-form call, starts that server first and has its builder hold the root
/// (`started`), even where `command` is refused before it reaches the server, and `command` runs once the catch-up
/// that hold queued has ended. Each call starts its own server, stopped when it returns, with a fresh state folder
/// outside the fixture root (`Server::outside_root`), so nothing the server writes there wakes the root's watcher.
fn run(root: &Path, command: &str, args: &[&str]) -> Answer {
    let _slot = crate::process_slot::process_slot(false);
    let server = crate::cli_server::Server::outside_root();
    let project = ["-p", root.to_str().unwrap()];
    crate::cli_server::started(&server, root, root, &["suspects", project[0], project[1]]);
    let output = server.command(root).arg(command).args(args).args(project).output().unwrap();
    Answer {
        code: output.status.code().unwrap(),
        out: String::from_utf8(output.stdout).unwrap(),
        err: String::from_utf8(output.stderr).unwrap(),
    }
}

fn signed(text: &str) -> String {
    let body = text.strip_suffix('\n').unwrap_or(text);
    let mut lines = body.split('\n').rev().peekable();
    let mut block_len = 0;
    while lines.peek().is_some_and(|line| {
        *line == "Index: [state]"
            || line.strip_prefix("Index: ")
                .and_then(|rest| rest.rsplit_once(" write "))
                .is_some_and(|(_, count)| !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit()))
    }) {
        block_len += lines.next().unwrap().len() + 1;
    }
    if block_len != 0 {
        if lines.peek().is_some_and(|line| line.starts_with("Folder: ")) {
            block_len += lines.next().unwrap().len() + 1;
        }
        while lines.peek().is_some_and(|line| line.starts_with("Stale: ")) {
            block_len += lines.next().unwrap().len() + 1;
        }
        let (before, block) = text.split_at(body.len() + 1 - block_len);
        let sep = if before.is_empty() || before.ends_with("\n\n") { "" } else { "\n" };
        return format!("{before}{sep}{PARTIAL_INDEX_SIGN}\n\n{block}");
    }
    let sep = if text.is_empty() { "" } else if text.ends_with('\n') { "\n" } else { "\n\n" };
    format!("{text}{sep}{PARTIAL_INDEX_SIGN}\n")
}

/// The `not-indexed` detail of a sparse answer here: every fixture tracks one path outside `inside`, `outside/b.rs`,
/// which `sparse-checkout set inside` leaves out of the folder, hence 1.
const NOT_INDEXED: &str = "1 file not in the index";
/// Rule 46's reason kinds in its order, the order a completeness line and object list their reasons in.
const REASON_ORDER: [&str; 8] =
    ["unresolved", "name-only", "dynamic", "not-indexed", "stale", "cut-short", "incomplete-index", "not-run"];
/// The words that tell each kind's text detail apart, in `REASON_ORDER`'s order.
const REASON_WORDS: [&str; 8] = [
    "unresolved reference",
    "bound by name only",
    "dynamic dispatch can reach",
    "not in the index",
    "on disk from the index",
    "cut short by",
    "last build or sync did not finish",
    "query not run",
];
const NOT_INDEXED_RANK: usize = 3;

/// `callers`, `impact` and `orphans`: the three answers whose completeness counts the paths a sparse folder does not
/// hold.
fn counts_unheld(command: &str) -> bool {
    matches!(command, "callers" | "impact" | "orphans")
}

/// `text` with `NOT_INDEXED` added to its one completeness line at its rule-46 place: `Complete.` becomes
/// `May be missing edges: 1 file not in the index`. Fails when the line is missing, a detail's kind cannot be told,
/// or the line already has a `not-indexed` reason, whose summed count this file cannot know.
fn with_not_indexed_line(text: &str) -> String {
    const MISSING: &str = "May be missing edges: ";
    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_string).collect();
    let at: Vec<usize> = (0..lines.len())
        .filter(|&i| {
            let line = lines[i].trim_end_matches('\n');
            line == "Complete." || line.starts_with(MISSING)
        })
        .collect();
    assert_eq!(at.len(), 1, "expected one completeness line in the full answer: {text:?}");
    let line = lines[at[0]].trim_end_matches('\n').to_string();
    let mut details: Vec<&str> = line.strip_prefix(MISSING).map_or_else(Vec::new, |rest| rest.split("; ").collect());
    let rank = |detail: &str| {
        let kinds: Vec<usize> = (0..REASON_WORDS.len()).filter(|&k| detail.contains(REASON_WORDS[k])).collect();
        assert_eq!(kinds.len(), 1, "cannot tell the kind of {detail:?} to place {NOT_INDEXED:?} in {line:?}");
        kinds[0]
    };
    let ranks: Vec<usize> = details.iter().map(|detail| rank(detail)).collect();
    assert!(!ranks.contains(&NOT_INDEXED_RANK), "the full answer already counts not-indexed files: {line:?}");
    let place = ranks.iter().position(|&r| r > NOT_INDEXED_RANK).unwrap_or(details.len());
    details.insert(place, NOT_INDEXED);
    let end = &lines[at[0]][line.len()..];
    lines[at[0]] = format!("{MISSING}{}{end}", details.join("; "));
    lines.concat()
}

/// `text` parsed and masked (`masked_json`), with `{"kind": "not-indexed", "detail": NOT_INDEXED}` inserted into
/// `completeness.reasons` at its rule-46 place and `complete` false. Fails as `with_not_indexed_line` does.
fn with_not_indexed_json(text: &str) -> Value {
    let mut value = masked_json(text);
    let completeness = value["completeness"].as_object_mut().unwrap_or_else(|| panic!("no completeness: {text}"));
    let reasons = completeness["reasons"].as_array_mut().unwrap_or_else(|| panic!("no reasons: {text}"));
    let ranks: Vec<usize> = reasons
        .iter()
        .map(|reason| {
            REASON_ORDER.iter().position(|kind| reason["kind"] == *kind).unwrap_or_else(|| panic!("unknown kind: {reason}"))
        })
        .collect();
    assert!(!ranks.contains(&NOT_INDEXED_RANK), "the full answer already counts not-indexed files: {text}");
    let place = ranks.iter().position(|&r| r > NOT_INDEXED_RANK).unwrap_or(reasons.len());
    reasons.insert(place, json!({"kind": REASON_ORDER[NOT_INDEXED_RANK], "detail": NOT_INDEXED}));
    completeness["complete"] = false.into();
    value
}

fn answer(command: &str, args: &[&str], kind: &str) {
    let fixture = if command == "implementations" {
        shape_project()
    } else if matches!(command, "explore" | "suspects" | "node" | "blast" | "orphans") {
        project_with_source("pub fn alpha() {}\n", true, true, &[symbol("alpha", NodeKind::Function, "alpha", "inside/a.rs", 1)], &[])
    } else {
        project()
    };
    let full = run(fixture.root(), command, args);
    assert_eq!(full.code, 0, "{full:?}");
    assert!(
        !full.out.contains(PARTIAL_INDEX_SIGN) && !full.err.contains(PARTIAL_INDEX_SIGN),
        "{full:?}"
    );
    if kind == "json" {
        serde_json::from_str::<serde_json::Value>(&full.out).unwrap();
    } else if kind == "zero" {
        assert!(full.out.is_empty() && !full.err.is_empty(), "{full:?}");
    } else {
        assert!(!full.out.is_empty(), "{full:?}");
    }
    if command == "implementations" && args[0] == "missing" {
        let message = if kind == "info_json" {
            let value: serde_json::Value = serde_json::from_str(&full.out).unwrap();
            value["message"].as_str().unwrap().to_string()
        } else {
            full.out.clone()
        };
        assert!(message.contains("Symbol \"missing\" not found"), "{full:?}");
    }
    git(fixture.root(), &["sparse-checkout", "set", "inside"]);
    settle_index(fixture.root());
    let sparse = run(fixture.root(), command, args);
    assert_eq!(sparse.code, 0, "{sparse:?}");
    match kind {
        "json" | "info_json" => {
            let mut expected = if counts_unheld(command) { with_not_indexed_json(&full.out) } else { masked_json(&full.out) };
            let mut actual = masked_json(&sparse.out);
            if matches!(command, "query" | "callers" | "node") {
                for (side, value) in [("sparse", &mut actual), ("full", &mut expected)] {
                    let saved = value.as_object_mut().and_then(|object| object.remove("saved"));
                    let keys: Vec<String> =
                        saved.as_ref().and_then(Value::as_object).map(|o| o.keys().cloned().collect()).unwrap_or_default();
                    assert_eq!(
                        keys,
                        ["files", "baseline_chars", "output_chars", "baseline_tokens", "output_tokens", "tokens_saved", "percent"],
                        "{side}: {sparse:?} / {full:?}"
                    );
                }
            }
            assert_eq!(actual, expected);
            assert_eq!(sparse.err, format!("{}{PARTIAL_INDEX_SIGN}\n", full.err));
        }
        "zero" => {
            assert_eq!(sparse.out, "");
            assert_eq!(masked(&sparse.err), masked(&signed(&full.err)));
        }
        _ => {
            assert_eq!(sparse.err, full.err);
            if full.out.lines().rev().find(|line| !line.is_empty()).is_some_and(|line| line.starts_with("Index: ")) {
                assert!(
                    sparse.out.lines().rev().find(|line| !line.is_empty()).is_some_and(|line| line.starts_with("Index: ")),
                    "{command}: sparse answer does not end with an Index line: {:?}",
                    sparse.out
                );
            }
            let expected = if counts_unheld(command) { with_not_indexed_line(&full.out) } else { full.out.clone() };
            assert_eq!(masked(&sparse.out), masked(&signed(&expected)));
        }
    }
}

macro_rules! cases {
    ($($name:ident: ($command:expr, $args:expr, $kind:expr)),+ $(,)?) => {
        $(#[test] fn $name() { answer($command, $args, $kind); })+
    };
}
cases! {
    zit_cli_partial_implementations: ("implementations", &["Shape"], "text"),
    zit_cli_partial_implementations_json: ("implementations", &["Shape", "--json"], "json"),
    zit_cli_partial_implementations_info: ("implementations", &["missing"], "text"),
    zit_cli_partial_implementations_info_json: ("implementations", &["missing", "--json"], "info_json"),
    zit_cli_partial_node_symbol: ("node", &["alpha"], "text"),
    zit_cli_partial_node_file: ("node", &["-f", "inside/a.rs"], "text"),
    zit_cli_partial_node_json: ("node", &["-f", "inside/a.rs", "--symbols-only", "--json"], "json"),
    zit_cli_partial_explore: ("explore", &["alpha"], "text"),
    zit_cli_partial_files: ("files", &[], "text"),
    zit_cli_partial_files_json: ("files", &["--json"], "json"),
    zit_cli_partial_suspects: ("suspects", &[], "text"),
    zit_cli_partial_suspects_json: ("suspects", &["--json"], "json"),
    zit_cli_partial_blast: ("blast", &["--base", "HEAD"], "text"),
    zit_cli_partial_blast_json: ("blast", &["--base", "HEAD", "--format", "json"], "json"),
    zit_cli_partial_grep: ("grep", &["alpha"], "text"),
    zit_cli_partial_grep_json: ("grep", &["alpha", "--json"], "json"),
    zit_cli_partial_grep_zero: ("grep", &["not_present"], "zero"),
    zit_cli_partial_orphans: ("orphans", &["--base", "HEAD"], "text"),
    zit_cli_partial_orphans_json: ("orphans", &["--base", "HEAD", "--json"], "json"),
    zit_cli_partial_callers: ("callers", &["alpha"], "text"),
    zit_cli_partial_callers_json: ("callers", &["alpha", "--json"], "json"),
    zit_cli_partial_callees: ("callees", &["alpha"], "text"),
    zit_cli_partial_callees_json: ("callees", &["alpha", "--json"], "json"),
    zit_cli_partial_impact: ("impact", &["alpha"], "text"),
    zit_cli_partial_impact_json: ("impact", &["alpha", "--json"], "json"),
    zit_cli_partial_query: ("query", &["alpha"], "text"),
    zit_cli_partial_query_json: ("query", &["alpha", "--json"], "json"),
    zit_cli_partial_context: ("context", &["alpha"], "text"),
    zit_cli_partial_context_json: ("context", &["alpha", "--format", "json"], "json"),
    zit_cli_partial_callers_not_present: ("callers", &["not_present"], "text"),
}

fn outside(command: &str, partial: bool) {
    let fixture = project();
    if partial {
        git(fixture.root(), &["sparse-checkout", "set", "inside"]);
        settle_index(fixture.root());
    }
    let result = match command {
        "files" => run(fixture.root(), command, &["--filter", "outside"]),
        "node" => run(fixture.root(), command, &["-f", "outside/b.rs"]),
        _ => run(fixture.root(), command, &["alpha", "--in", "outside"]),
    };
    match (command, partial) {
        ("node", true) => {
            assert_eq!(result.code, 0, "{result:?}");
            assert_eq!(
                masked(&result.out),
                signed(&format!("{}\n\nIndex: [state]\n", outside_folder_text("outside/b.rs")))
            );
            assert_eq!(result.err, "");
        }
        ("node", false) => {
            assert_eq!(result.code, 0, "{result:?}");
            assert!(
                result
                    .out
                    .contains("No indexed file matches \"outside/b.rs\"."),
                "{result:?}"
            );
            assert!(!result.out.contains(PARTIAL_INDEX_SIGN));
            assert_eq!(result.err, "");
        }
        ("files", true) => {
            assert_eq!(result.code, 0);
            assert_eq!(
                masked(&result.out),
                signed(&format!(
                    "{} {}\n\nIndex: [state]\n",
                    UNICODE_GLYPHS.info,
                    outside_folder_text("outside")
                ))
            );
            assert_eq!(result.err, "");
        }
        ("files", false) => {
            assert_eq!(result.code, 0);
            assert!(
                result.out.contains("No files found matching the criteria."),
                "{result:?}"
            );
            assert!(!result.out.contains(PARTIAL_INDEX_SIGN));
        }
        ("grep", true) => {
            assert_eq!(result.code, 1);
            assert_eq!(result.out, "");
            assert_eq!(
                result.err,
                format!("✗ {}\n", outside_folder_text("outside"))
            );
        }
        _ => {
            assert_eq!(result.code, 1);
            assert_eq!(result.out, "");
            assert!(result.err.contains("outside"), "{result:?}");
            assert!(!result.err.contains(PARTIAL_INDEX_SIGN));
            assert!(!result.err.contains(&outside_folder_text("outside")));
        }
    }
}
macro_rules! outside_cases {
    ($($name:ident: ($command:expr, $partial:expr)),+ $(,)?) => {
        $(#[test] fn $name() { outside($command, $partial); })+
    };
}
outside_cases! {
    zit_cli_partial_node_outside_full: ("node", false),
    zit_cli_partial_node_outside: ("node", true),
    zit_cli_partial_files_outside_full: ("files", false),
    zit_cli_partial_files_outside: ("files", true),
    zit_cli_partial_grep_outside_full: ("grep", false),
    zit_cli_partial_grep_outside: ("grep", true),
}

fn graph_outside(command: &str, json: bool) {
    let (fixture, symbol) = if command == "implementations" { (shape_project(), "Shape") } else { (project(), "alpha") };
    let mut args = vec![symbol, "--file", "outside/b.rs"];
    if json {
        args.push("--json");
    }
    let full = run(fixture.root(), command, &args);
    assert_eq!(full.code, 0, "{full:?}");
    assert!(!full.out.contains(PARTIAL_INDEX_SIGN));
    assert!(!full.err.contains(PARTIAL_INDEX_SIGN));
    let old = format!("no definition of \"{symbol}\" matches file \"outside/b.rs\" — showing all definitions instead.");
    let note = format!(
        "{} Showing all definitions of \"{symbol}\" instead.",
        outside_folder_text("outside/b.rs")
    );
    if json {
        let value: serde_json::Value = serde_json::from_str(&full.out).unwrap();
        assert_eq!(value["note"], old);
    } else {
        assert_eq!(full.out.lines().next().unwrap(), format!("{} {old}", UNICODE_GLYPHS.warn));
    }
    git(fixture.root(), &["sparse-checkout", "set", "inside"]);
    settle_index(fixture.root());
    let sparse = run(fixture.root(), command, &args);
    assert_eq!(sparse.code, 0, "{sparse:?}");
    if json {
        let value: serde_json::Value = serde_json::from_str(&sparse.out).unwrap();
        assert_eq!(value["note"], note);
        assert_eq!(sparse.err, format!("{}{PARTIAL_INDEX_SIGN}\n", full.err));
    } else {
        let expected = full.out.replacen(&old, &note, 1);
        let expected = if counts_unheld(command) { with_not_indexed_line(&expected) } else { expected };
        assert_eq!(masked(&sparse.out), masked(&signed(&expected)));
        assert_eq!(sparse.err, full.err);
    }
    assert!(!sparse.out.contains(&old));
    assert!(!sparse.err.contains(&old));
}

macro_rules! graph_outside_cases {
    ($($name:ident: ($command:expr, $json:expr)),+ $(,)?) => {
        $(#[test] fn $name() { graph_outside($command, $json); })+
    };
}

graph_outside_cases! {
    zit_cli_partial_implementations_outside: ("implementations", false),
    zit_cli_partial_implementations_outside_json: ("implementations", true),
    zit_cli_partial_impact_outside: ("impact", false),
    zit_cli_partial_impact_outside_json: ("impact", true),
    zit_cli_partial_callers_outside: ("callers", false),
}

#[test]
fn zit_cli_partial_implementations_error_has_no_sign() {
    let fixture = shape_project();
    git(fixture.root(), &["sparse-checkout", "set", "inside"]);
    settle_index(fixture.root());
    let result = run(fixture.root(), "implementations", &["Shape", "--not-an-option"]);
    assert_eq!(result.code, 1, "{result:?}");
    assert!(!result.out.contains(PARTIAL_INDEX_SIGN));
    assert!(!result.err.contains(PARTIAL_INDEX_SIGN));
}

#[test]
fn zit_cli_partial_error_has_no_sign() {
    let fixture = project();
    git(fixture.root(), &["sparse-checkout", "set", "inside"]);
    settle_index(fixture.root());
    let result = run(fixture.root(), "grep", &["["]);
    assert_eq!(result.code, 1, "{result:?}");
    assert!(!result.out.contains(PARTIAL_INDEX_SIGN));
    assert!(!result.err.contains(PARTIAL_INDEX_SIGN));
}

fn hook(root: &Path) -> Answer {
    let _slot = crate::process_slot::process_slot(false);
    let server = crate::cli_server::Server::outside_root();
    crate::cli_server::started(&server, root, root, &["suspects", "-p", root.to_str().unwrap()]);
    let mut child = server.command(root).arg("prompt-hook")
        .env_remove("CCTING_NO_PROMPT_HOOK").env_remove("CCTING_PROMPT_HOOK")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    if let Err(e) = child.stdin.take().unwrap().write_all(br#"{"prompt":"how does alpha work?"}"#) {
        // If the hook has already exited when this write runs, it fails with BrokenPipe; its output is checked.
        assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "stdin write: {e}");
    }
    let output = child.wait_with_output().unwrap();
    Answer {
        code: output.status.code().unwrap(),
        out: String::from_utf8(output.stdout).unwrap(),
        err: String::from_utf8(output.stderr).unwrap(),
    }
}

fn hook_case(long: bool) {
    let fixture = if long {
        project_with_source(
            &format!("pub fn alpha() {{ /* {} */ }}\n", "x".repeat(10_000)),
            true,
            false,
            &[symbol("alpha", NodeKind::Function, "alpha", "inside/a.rs", 1)],
            &[],
        )
    } else {
        project()
    };
    let full = hook(fixture.root());
    assert_eq!(full.code, 0, "{full:?}");
    assert!(full.out.contains("<ccting_context"), "{full:?}");
    assert!(!full.out.contains(PARTIAL_INDEX_SIGN));
    if long {
        let body = full.out.split_once(">\n").unwrap().1;
        let before_truncation = body
            .split_once("\n…(truncated; call explore for the rest)")
            .unwrap()
            .0;
        assert_eq!(before_truncation.encode_utf16().count(), 9_000);
    }
    git(fixture.root(), &["sparse-checkout", "set", "inside"]);
    settle_index(fixture.root());
    let sparse = hook(fixture.root());
    assert_eq!(sparse.code, 0, "{sparse:?}");
    assert_eq!(sparse.err, full.err);
    if long {
        let body = sparse.out.split_once(">\n").unwrap().1;
        assert!(body.starts_with(&format!("{PARTIAL_INDEX_SIGN}\n\n")));
        let before_truncation = body
            .split_once("\n…(truncated; call explore for the rest)")
            .unwrap()
            .0;
        assert_eq!(before_truncation.encode_utf16().count(), 9_000);
    } else {
        assert_eq!(
            masked(&sparse.out),
            masked(&full.out.replacen(">\n", &format!(">\n{PARTIAL_INDEX_SIGN}\n\n"), 1))
        );
    }
}
#[test]
fn zit_cli_partial_hook() {
    hook_case(false);
}
#[test]
fn zit_cli_partial_hook_over_cap() {
    hook_case(true);
}
