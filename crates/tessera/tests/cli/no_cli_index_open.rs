// codechi:test rit
//! No CLI command opens the index in its own process: the machine server answers (server spec rules 39 and 40).
//!
//! Each command runs under macOS `sandbox-exec` with a profile that denies reading the data of, and writing, any
//! file under the fixture's index folder; its metadata stays readable. The machine server is started
//! outside the sandbox first, so it reads the index as usual. A command that opens the index in the CLI process
//! (the database or a probe of its schema) fails to read it; a command the server answers prints index data, and
//! `changed` prints the paths the server accepted for re-read. The commands to cover are not listed by hand: every
//! name the `ToolRegistry` holds as a CLI command (`prompt-hook` among them) and every tool's command name must have
//! a row in `ROWS`, except `status`, which is checked on its own below. `prompt-hook`'s row is given a payload on
//! stdin. The `status` answers, sandboxed and plain, are
//! checked first, before `changed` moves the index: to be byte-equal, to carry the fixture's project path (and, in
//! JSON, its `indexPath`), and against fixed text and JSON pins with only paths, sizes, times, versions and write
//! counts masked, the text's WAL size line dropped and the index revision set to the fixture's HEAD; the text kind
//! rows, which the pin collapses, are compared with `KIND_ROWS`. Sandboxed `sync`, `init`, `index` and `uninit`
//! check that the server's builder can write and remove indexes without the CLI accessing the index folder. Init and
//! index also check the builder's progress output, including verbose and quiet modes.

use crate::masked_status_json::masked_status_json;
use crate::masked_status_text::masked_status_text;
use crate::process_slot::process_slot;
use crate::repo::Repo;
use crate::cli_server::{started, Server};
use ::store::location::{DATABASE_FILENAME, DEFAULT_INDEX_DIR};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const SANDBOX_EXEC: &str = "/usr/bin/sandbox-exec";
const SEPARATELY_CHECKED_COMMAND: &str = "status";
/// Tools whose command name is not the tool name.
const TOOL_ALIASES: &[(&str, &str)] = &[("search", "query")];

/// The fixture holds `Repo`'s `src/app/a.ts` (one exported constant) and `src/a.rs`: two file nodes, five Rust
/// functions, one trait, one struct and the constant make 10 nodes, with 13 edges.
const STATUS_TEXT: &str = concat!(
    "\nTing Status\n\nProject: <path>\n\nIndex Statistics:\n",
    "  Files:     2\n  Nodes:     10\n  Edges:     13\n  DB Size:   <N> MB\n",
    "  Backend:   PersistenceKit (SQLite) — full WAL + search sidecar\n  Journal:   wal\n\n",
    "Nodes by Kind:\n  <kinds>\n\nFiles by Language:\n  rust            1\n  typescript      1\n\n",
    "[OK] Index is up to date\n\n",
    "Index: <head> write <N>\n",
);
/// The text's kind rows, largest count first and ties in name order; the TypeScript `const` is a `constant`.
const KIND_ROWS: &[&str] = &[
    "  function        5",
    "  file            2",
    "  constant        1",
    "  struct          1",
    "  trait           1",
];
/// Every per-language and per-kind object is in name order, as the store and `read_status_facts` sort them.
const STATUS_JSON: &str = concat!(
    r#"{"initialized":true,"version":"<version>","projectPath":"<path>","indexPath":"<path>","lastIndexed":"<ts>","#,
    r#""fileCount":2,"nodeCount":10,"edgeCount":13,"dbSizeBytes":"<N>","walSizeBytes":"<N>","#,
    r#""backend":"PersistenceKit (SQLite) — full WAL + search sidecar","journalMode":"wal","#,
    r#""nodesByKind":{"constant":1,"file":2,"function":5,"struct":1,"trait":1},"#,
    r#""languages":["rust","typescript"],"filesByLanguage":{"rust":1,"typescript":1},"#,
    r#""parsedFilesByLanguage":{"rust":1,"typescript":1},"unparsedLanguages":[],"#,
    r#""pendingChanges":{"added":0,"modified":0,"removed":0},"worktreeMismatch":null,"rebuildInProgress":false,"#,
    r#""index":{"builtWithVersion":"<version>","builtWithExtractionVersion":"<extraction>","#,
    r#""currentExtractionVersion":"<extraction>","reindexRecommended":false,"frameworksChangedSinceIndex":null,"#,
    r#""state":"complete","pendingRefs":0,"filesNeedingReindex":0,"filesWithParseErrors":0},"#,
    r#""indexState":[{"folder":"<path>","revision":"<head>","writes":"<N>"}]}"#,
);

/// The first commit the test adds, to `src/a.rs` beside `Repo`'s `a.ts`: a call (`alpha` -> `beta`), a trait with
/// one implementation and a call cycle.
const FIRST: &str = "pub fn alpha() { beta(); }\npub fn beta() {}\npub trait Shape {}\npub struct Square;\n\
impl Shape for Square {}\npub fn ping() { pong(); }\npub fn pong() { ping(); }\n";
/// The second commit adds `gamma`, which calls `beta` and which nothing calls: blast's seed and orphans' finding.
const SECOND: &str = "pub fn gamma() { beta(); }\n";

/// Each command with its arguments and a token in stdout that only the server's answer has: for the reading
/// commands, one read from the fixture's index, or for the Xiu commands words only the server's answer carries: an id
/// line such as `src/a.rs::alpha`, which the CLI, holding only the bare name, cannot make; `imports`' `No import
/// statements found in src/a.rs`; `module-path`'s not_found words (the fixture has no crate root). For
/// `prompt-hook`, its injected context; for `changed`, its `accepted` key, whose list is parsed and must be
/// `["src/a.rs"]` (`accepts_a_rs`), since the spec fixes no print style for it; for `parse-check`, its check of
/// empty stdin. `checkpoint`'s token is `head=` followed by the fixture's HEAD, added where the rows are checked.
/// The sandboxed `init` and `uninit` checks run on a second fixture, schemaless `init` on a third; `index` runs on
/// the first, after `sync`.
const ROWS: &[(&[&str], &str)] = &[
    (&["query", "alpha"], "src/a.rs:1"),
    (&["callers", "beta"], "gamma"),
    (&["callees", "alpha"], "beta"),
    (&["impact", "beta"], "gamma"),
    (&["files"], "a.rs"),
    (&["blast", "--base", "HEAD~1"], "gamma"),
    (&["checkpoint"], "head="),
    (&["implementations", "Shape"], "Square"),
    (&["cycles"], "No circular imports found"),
    (&["context", "alpha"], "pub fn alpha()"),
    (&["affected", "src/a.rs"], "No test files reached"),
    (&["grep", "beta"], "src/a.rs:L2"),
    (&["orphans", "--base", "HEAD~1"], "gamma"),
    (&["symbol", "alpha", "--json"], "pub fn alpha()"),
    (&["symbols-in", "src/a.rs", "--json"], "alpha"),
    (&["parse-check", "src/a.rs", "--json"], "\"parses\":true"),
    (&["references", "alpha"], "src/a.rs::alpha"),
    (&["reachable", "beta"], "src/a.rs::gamma"),
    (&["orphaned-by", "gamma"], "src/a.rs::gamma"),
    (&["module-path", "src/a.rs", "rust"], "src/a.rs has no rust module path"),
    (&["imports", "src/a.rs"], "No import statements found in src/a.rs"),
    (&["inline-check", "alpha"], "src/a.rs::alpha"),
    (&["node", "alpha"], "pub fn alpha()"),
    (&["node", "-f", "src/a.rs", "--symbols-only", "--json"], "gamma"),
    (&["explore", "alpha"], "pub fn alpha()"),
    (&["suspects"], "No suspect call edges."),
    (&["prompt-hook"], "<ccting_context"),
    (&["stats"], "Tokens saved (estimates)"),
    // Last: `changed` has the server re-read the file, so no row after it reads an index it moved.
    (&["changed", "src/a.rs", "--json"], "\"accepted\""),
];

/// Whether `stdout` is one JSON object whose `accepted` list is exactly `["src/a.rs"]`, in whatever print style.
fn accepts_a_rs(stdout: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(stdout).is_ok_and(|value| value["accepted"] == serde_json::json!(["src/a.rs"]))
}

fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

fn commit(root: &Path, source: &str, message: &str) {
    std::fs::write(root.join("src/a.rs"), source).unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", message]);
}

/// Denies reading the data of, and writing, every file under `root`'s index folder, except its `.gitignore`, which git
/// reads for a status and which is no part of the index.
fn profile(root: &Path) -> String {
    let index = root.join(DEFAULT_INDEX_DIR);
    format!(
        "(version 1)(allow default)(deny file-read-data file-write* (subpath \"{}\"))\
         (allow file-read-data (literal \"{}\"))",
        index.display(),
        index.join(".gitignore").display()
    )
}

/// The binary with `args`, optional stdin and extra environment, inside the sandbox.
fn sandboxed(server: &Server, root: &Path, profile: &str, args: &[&str], env: &[(&str, &str)], stdin: Option<&str>) -> Output {
    let plain = server.command(root);
    let mut command = Command::new(SANDBOX_EXEC);
    command.args(["-p", profile]).arg(plain.get_program()).args(args).current_dir(root);
    for (key, value) in plain.get_envs() {
        match value {
            Some(value) => command.env(key, value),
            None => command.env_remove(key),
        };
    }
    command.envs(env.iter().copied());
    if let Some(input) = stdin {
        command.env_remove("CCTING_NO_PROMPT_HOOK").env_remove("CCTING_PROMPT_HOOK");
        let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        if let Err(e) = child.stdin.take().unwrap().write_all(input.as_bytes()) {
            // If the command has already exited when this write runs, it fails with BrokenPipe; its output is checked.
            assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "stdin write: {e}");
        }
        child.wait_with_output().unwrap()
    } else {
        command.output().unwrap()
    }
}

fn assert_project_path(path: &str, root: &Path, canonical: &Path) {
    assert!(path == root.to_str().unwrap() || path == canonical.to_str().unwrap(), "unexpected project path: {path}");
}

fn assert_text_status(text: &str, root: &Path, canonical: &Path, expected: &str) {
    let project = text.lines().find_map(|line| line.strip_prefix("Project: ")).unwrap();
    assert_project_path(project, root, canonical);
    let kinds: Vec<_> =
        text.split_once("Nodes by Kind:\n").unwrap().1.lines().take_while(|line| !line.is_empty()).collect();
    assert_eq!(kinds, KIND_ROWS);
    assert_eq!(masked_status_text(text), expected);
}

fn assert_json_status(text: &str, root: &Path, canonical: &Path, expected: &serde_json::Value) {
    let actual: serde_json::Value = serde_json::from_str(text).unwrap();
    let project = actual["projectPath"].as_str().unwrap();
    assert_project_path(project, root, canonical);
    assert_eq!(actual["indexPath"].as_str().unwrap(), Path::new(project).join(DEFAULT_INDEX_DIR).to_str().unwrap());
    let masked: serde_json::Value = serde_json::from_str(&masked_status_json(text)).unwrap();
    assert_eq!(&masked, expected);
    assert_eq!(masked.to_string(), expected.to_string());
}

/// Every command answers from a CLI process that cannot read the index, so none opens it itself.
#[test]
fn zit_no_cli_command_opens_the_index_the_server_answers() {
    let registry = ::cli::registry::tool_registry();
    let mut names: Vec<String> = registry.cli_command_names().into_iter().map(str::to_owned).collect();
    assert!(names.iter().any(|name| name == "prompt-hook"), "prompt-hook is not registered");
    names.extend(registry.definitions().into_iter().map(|definition| {
        let name = definition["name"].as_str().unwrap();
        TOOL_ALIASES.iter().find(|(tool, _)| *tool == name).map_or_else(
            || name.replace('_', "-"),
            |(_, command)| (*command).to_owned(),
        )
    }));
    let missing: Vec<_> = names.iter().filter(|name| {
        name.as_str() != SEPARATELY_CHECKED_COMMAND && !ROWS.iter().any(|(args, _)| args[0] == name.as_str())
    }).collect();
    assert!(missing.is_empty(), "commands missing sandbox rows: {missing:?}");

    let _slot = process_slot(false);
    let fixture = Repo::new("no-cli-index-open");
    let fresh_fixture = Repo::new("no-cli-index-open-fresh");
    let root2 = fresh_fixture.repo();
    let profile2 = profile(&root2);
    let root = fixture.repo();
    std::fs::create_dir_all(root.join("src")).unwrap();
    commit(&root, FIRST, "first");
    commit(&root, &format!("{FIRST}{SECOND}"), "second");
    let head = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
    let server = Server::new(fixture.dir.join("state"));

    let init = server.command(&root).args(["init", "-y"]).arg(&root).output().unwrap();
    assert_eq!(init.status.code(), Some(0), "init: {}", String::from_utf8_lossy(&init.stderr));
    // Started outside the sandbox, the server reads the index; the sandboxed commands below only reach it.
    let warm = started(&server, &root, &root, &["explore", "alpha"]);
    assert_eq!(warm.status.code(), Some(0), "explore: {}", String::from_utf8_lossy(&warm.stderr));

    // The profile must deny the index's data, or a passing row would prove nothing.
    let profile = profile(&root);
    let mut cat = Command::new(SANDBOX_EXEC);
    let cat = cat.args(["-p", &profile, "/bin/cat"]).arg(root.join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME)).output().unwrap();
    assert!(!cat.status.success(), "the sandbox let the index be read");
    assert!(String::from_utf8_lossy(&cat.stderr).contains("Operation not permitted"), "{cat:?}");

    // Status first: the rows end with `changed`, which has the server re-read the file and moves the index.
    let expected_text = STATUS_TEXT.replace("<head>", &head);
    let mut expected_json: serde_json::Value = serde_json::from_str(STATUS_JSON).unwrap();
    expected_json["indexState"][0]["revision"] = head.clone().into();
    let canonical = std::fs::canonicalize(&root).unwrap();

    // Fix glyphs and colours; mask fields that vary between runs or with the build, and collapse kind rows for the pin.
    let env = [("CCTING_ASCII", "1"), ("NO_COLOR", "1")];
    for args in [&["status"][..], &["status", "-j"][..]] {
        let plain = server.command(&root).args(args).envs(env).output().unwrap();
        let confined = sandboxed(&server, &root, &profile, args, &env, None);
        assert_eq!(plain.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&plain.stderr));
        assert_eq!(confined.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&confined.stderr));
        assert_eq!(confined.stdout, plain.stdout, "{args:?}");
        for output in [&confined.stdout, &plain.stdout] {
            let text = std::str::from_utf8(output).unwrap();
            if args.len() == 1 {
                assert_text_status(text, &root, &canonical, &expected_text);
            } else {
                assert_json_status(text, &root, &canonical, &expected_json);
            }
        }
    }

    let mut failures = Vec::new();
    let hook_input = serde_json::json!({"prompt": "how does alpha work?", "cwd": root}).to_string();
    for (args, token) in ROWS {
        let stdin = (args[0] == "prompt-hook").then_some(hook_input.as_str());
        let output = sandboxed(&server, &root, &profile, args, &[], stdin);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let token = if args[0] == "checkpoint" { format!("{token}{head}") } else { token.to_string() };
        // checkpoint exits 3 when the index is behind the tree; 1 is a failure.
        let code_ok = match args[0] {
            "checkpoint" => matches!(output.status.code(), Some(0 | 3)),
            _ => output.status.code() == Some(0),
        };
        let answered = stdout.contains(&token) && (args[0] != "changed" || accepts_a_rs(&stdout));
        if !code_ok || !answered {
            failures.push(format!(
                "{}: exit {:?}, answered with {token:?}: {}; stderr: {}",
                args.join(" "),
                output.status.code(),
                answered,
                String::from_utf8_lossy(&output.stderr).trim_end()
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} commands did not answer without reading the index:\n{}",
        failures.len(),
        ROWS.len(),
        failures.join("\n")
    );

    let sync = sandboxed(&server, &root, &profile, &["sync"], &env, None);
    let stdout = String::from_utf8_lossy(&sync.stdout);
    assert_eq!(sync.status.code(), Some(0), "sync: stdout: {stdout}; stderr: {}", String::from_utf8_lossy(&sync.stderr));
    assert!(stdout.contains("[i] Already up to date\nDone\n"), "sync: {stdout}");

    let init = sandboxed(&server, &root2, &profile2, &["init", "-y", root2.to_str().unwrap()], &env, None);
    let stdout = String::from_utf8_lossy(&init.stdout);
    assert_eq!(init.status.code(), Some(0), "init: stdout: {stdout}; stderr: {}", String::from_utf8_lossy(&init.stderr));
    assert!(stdout.contains("Initialized in"), "init: {stdout}");
    let after_init = stdout.split_once("Initialized in").unwrap().1;
    // The rail line before the phase lines is not pinned: only the phase lines and their order are.
    let after_parsing = after_init.split_once("\nScanning files...\nParsing code...\n")
        .unwrap_or_else(|| panic!("init: missing scanning and parsing phase lines: {stdout}")).1;
    let after_linking = after_parsing.split_once("Resolving refs...\nLinking dynamic dispatch...\n")
        .unwrap_or_else(|| panic!("init: missing resolving and linking phase lines: {stdout}")).1;
    let after_summary = after_linking.split_once("Indexed ")
        .unwrap_or_else(|| panic!("init: missing summary after phases: {stdout}")).1;
    assert!(after_summary.contains("Done"), "init: missing outro after summary: {stdout}");
    assert!(root2.join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME).is_file());

    let init_again = sandboxed(&server, &root2, &profile2, &["init", "-y", root2.to_str().unwrap()], &env, None);
    let stdout = String::from_utf8_lossy(&init_again.stdout);
    assert_eq!(init_again.status.code(), Some(0), "init again: stdout: {stdout}; stderr: {}", String::from_utf8_lossy(&init_again.stderr));
    assert!(stdout.contains("Already initialized in"), "init again: {stdout}");
    assert!(stdout.contains("index\" to re-index"), "init again: {stdout}");
    assert!(!stdout.contains(&format!("Initialized in {}", root2.display())), "init again: {stdout}");

    let index = sandboxed(&server, &root, &profile, &["index", "--verbose"], &env, None);
    let stdout = String::from_utf8_lossy(&index.stdout);
    assert_eq!(index.status.code(), Some(0), "index: stdout: {stdout}; stderr: {}", String::from_utf8_lossy(&index.stderr));
    assert!(stdout.contains("Indexing project"), "index: {stdout}");
    let after_heading = stdout.split_once("Indexing project").unwrap().1;
    let phases = regex::Regex::new(r"(?m)^\[\d+\.\ds\] Phase: (scanning|parsing)$").unwrap();
    let phases: Vec<_> = phases.captures_iter(after_heading).map(|caps| caps[1].to_owned()).collect();
    assert!(phases.starts_with(&["scanning".to_owned(), "parsing".to_owned()]), "index phases: {stdout}");
    let files_found = regex::Regex::new(r"(?m)^\[\d+\.\ds\]   1 files found$").unwrap();
    assert!(files_found.is_match(after_heading), "index files found: {stdout}");
    let counted = regex::Regex::new(r"(?m)^\[\d+\.\ds\]   \d+/\d+ \(\d+%\)(?: - .+)?$").unwrap();
    assert!(counted.is_match(after_heading), "index counted progress: {stdout}");
    assert_eq!(stdout.lines().last(), Some("Done"), "index: {stdout}");

    let quiet = sandboxed(&server, &root, &profile, &["index", "--quiet", "--verbose"], &env, None);
    assert_eq!(quiet.status.code(), Some(0), "quiet index: stdout: {}; stderr: {}", String::from_utf8_lossy(&quiet.stdout), String::from_utf8_lossy(&quiet.stderr));
    assert!(quiet.stdout.is_empty(), "quiet index: {}", String::from_utf8_lossy(&quiet.stdout));

    let empty = fixture.dir.join("empty");
    std::fs::create_dir(&empty).unwrap();
    for (args, token) in [(&["status"][..], "Not initialized"), (&["status", "-j"][..], "\"initialized\":false")] {
        let output = server.command(&empty).args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(stdout.contains(token), "{args:?}: {stdout}");
        if args.len() == 1 {
            assert!(stdout.contains(empty.to_str().unwrap()), "{args:?}: {stdout}");
        }
    }

    let db = root2.join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME);
    let lock = root2.join(DEFAULT_INDEX_DIR).join("writer.pid");
    let acquired = ::host_lock::writer::try_acquire_writer_lock_at_path_in(&root2, &lock, "builder", None, || {
        ::host_lock::writer::read_index_identity_at_database(&db)
    }).unwrap();
    assert!(matches!(acquired, ::host_lock::writer::WriterAcquire::Acquired { .. }), "{acquired:?}");
    let refused = sandboxed(&server, &root2, &profile2, &["uninit", "--force"], &env, None);
    let stderr = String::from_utf8_lossy(&refused.stderr);
    assert_eq!(refused.status.code(), Some(1), "uninit with writer: {stderr}");
    assert!(stderr.contains("Failed to uninitialize:"), "{stderr}");
    assert!(stderr.contains(&format!("writer lock held by PID {}", std::process::id())), "{stderr}");
    assert!(db.is_file(), "uninit removed the database while the writer held its lock");
    ::host_lock::writer::release_writer_lock_at_path(&lock);

    let uninit = sandboxed(&server, &root2, &profile2, &["uninit", "--force"], &env, None);
    let stdout = String::from_utf8_lossy(&uninit.stdout);
    assert_eq!(uninit.status.code(), Some(0), "uninit: stdout: {stdout}; stderr: {}", String::from_utf8_lossy(&uninit.stderr));
    assert!(stdout.contains("Removed Ting from"), "uninit: {stdout}");
    assert!(!root2.join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME).exists());

    let verbose_init = sandboxed(&server, &root2, &profile2, &["init", "-y", "--verbose", root2.to_str().unwrap()], &env, None);
    let stdout = String::from_utf8_lossy(&verbose_init.stdout);
    assert_eq!(verbose_init.status.code(), Some(0), "verbose init: stdout: {stdout}; stderr: {}", String::from_utf8_lossy(&verbose_init.stderr));
    assert!(stdout.contains("Initialized in"), "verbose init: {stdout}");
    let scanning = regex::Regex::new(r"(?m)^\[\d+\.\ds\] Phase: scanning$").unwrap();
    assert!(scanning.is_match(stdout.split_once("Initialized in").unwrap().1), "verbose init scanning: {stdout}");
    assert!(!stdout.lines().any(|line| line == "Scanning files..."), "verbose init: {stdout}");

    let schemaless_fixture = Repo::new("no-cli-index-open-schemaless");
    let root3 = schemaless_fixture.repo();
    std::fs::create_dir(root3.join(DEFAULT_INDEX_DIR)).unwrap();
    std::fs::write(root3.join(DEFAULT_INDEX_DIR).join(".gitignore"), "*\n").unwrap();
    std::fs::write(root3.join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME), "").unwrap();
    let rebuilt = sandboxed(&server, &root3, &self::profile(&root3), &["init", "-y", root3.to_str().unwrap()], &env, None);
    let stdout = String::from_utf8_lossy(&rebuilt.stdout);
    assert_eq!(rebuilt.status.code(), Some(0), "schemaless init: stdout: {stdout}; stderr: {}", String::from_utf8_lossy(&rebuilt.stderr));
    assert!(stdout.contains("without the Ting schema"), "schemaless init: {stdout}");
    assert!(stdout.contains("Initialized in"), "schemaless init: {stdout}");
}

#[test]
fn zit_the_rebuild_warning_comes_from_the_server() {
    let _slot = process_slot(false);
    let fixture = Repo::new("rebuild-warning-server");
    let root = fixture.repo();
    std::fs::create_dir_all(root.join("src")).unwrap();
    commit(&root, FIRST, "first");
    let server = Server::new(fixture.dir.join("state"));
    let init = server.command(&root).args(["init", "-y"]).arg(&root).output().unwrap();
    assert_eq!(init.status.code(), Some(0), "init: {}", String::from_utf8_lossy(&init.stderr));
    let warm = started(&server, &root, &root, &["explore", "alpha"]);
    assert_eq!(warm.status.code(), Some(0), "explore: {}", String::from_utf8_lossy(&warm.stderr));

    let db = root.join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME);
    let lock = root.join(DEFAULT_INDEX_DIR).join(::host_lock::writer::REBUILD_LOCK_FILE);
    let acquired = ::host_lock::writer::try_acquire_writer_lock_at_path_in(&root, &lock, "test-hold", None, || {
        ::host_lock::writer::read_index_identity_at_database(&db)
    }).unwrap();
    assert!(matches!(acquired, ::host_lock::writer::WriterAcquire::Acquired { .. }), "{acquired:?}");

    let profile = profile(&root);
    let mut failures = Vec::new();
    for args in [&["explore", "alpha"][..], &["node", "alpha"][..], &["callers", "beta"][..]] {
        let output = sandboxed(&server, &root, &profile, args, &[], None);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let warning = stderr.lines().any(|line| line.contains("An index rebuild") && line.contains("is running in another process"));
        if output.status.code() != Some(0) || !warning {
            failures.push(format!("{}: exit {:?}, warning {warning}, stderr: {stderr}", args.join(" "), output.status.code()));
        }
    }
    ::host_lock::writer::release_writer_lock_at_path(&lock);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
