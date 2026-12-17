// codechi:test rit
//! Fork 4fdda779 explore-cobol-copybook.test.ts:101-161, joining real extract/index/store,
//! tools' context retrieval and registered explore handler; the CLI case runs the shipped `ccting` binary.

use super::indexed_repo::IndexedRepo;
use super::tool_explore_calls::explore;
use ::shared::NodeKind;
use ::tool_explore::explore::context::{find_relevant_context, FindRelevantContextOptions};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;

const TESTPROG: &str = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. TESTPROG.\n       PROCEDURE DIVISION.\n       UP-INCLUDE-COPYBOOK SECTION.\n       UP-INCLUDE-COPYBOOK-10.\n           EXEC SQL INCLUDE MYCOPYBOOK END-EXEC.\n";

const COPYBOOK_PROJECT: &[(&str, &str)] = &[
    ("cpy/CVACT01Y.cpy", "       01  ACCOUNT-RECORD.\n           05  ACCT-ID          PIC 9(11).\n           05  ACCT-CURR-BAL    PIC S9(10)V99.\n"),
    ("cbl/ACCTUPDT.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. ACCTUPDT.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       COPY CVACT01Y.\n       01  WS-COUNT    PIC 9(4) VALUE 0.\n       PROCEDURE DIVISION.\n       MAIN-PARA.\n           MOVE 1 TO ACCT-ID\n           STOP RUN.\n"),
    ("cbl/ACCTVIEW.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. ACCTVIEW.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       COPY CVACT01Y.\n       PROCEDURE DIVISION.\n       MAIN-PARA.\n           DISPLAY ACCT-CURR-BAL\n           STOP RUN.\n"),
    ("cbl/CBACT01C.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. CBACT01C.\n       PROCEDURE DIVISION.\n       MAIN-PARA.\n           DISPLAY \"BATCH\"\n           STOP RUN.\n"),
];

// Fork :101-110: render the include site without inventing a member source file.
#[test]
fn rit_missing_copybook_explore_renders_exec_sql_include_and_honest_source_note() {
    let repo = IndexedRepo::new("copybook-missing", &[("TESTPROG.cbl", TESTPROG)]);
    let text = explore(&repo, json!({"query": "MYCOPYBOOK"}));
    assert!(!text.contains("No relevant code found"), "{text}");
    assert!(
        text.contains("`TESTPROG.cbl:6` — EXEC SQL INCLUDE"),
        "{text}"
    );
    assert!(
        text.lines().any(|line| line.trim_start().starts_with("6\t")
            && line.contains("EXEC SQL INCLUDE MYCOPYBOOK END-EXEC.")),
        "{text}"
    );
    assert!(text.contains("no indexed source"), "{text}");
}

// Fork :112-133: the exact copybook is pinned before both including programs, not a fuzzy namesake.
#[test]
fn rit_indexed_copybook_explore_pins_source_before_every_include_site() {
    let repo = IndexedRepo::new("copybook-pinned", COPYBOOK_PROJECT);
    let text = explore(&repo, json!({"query": "CVACT01Y"}));
    assert!(!text.contains("No relevant code found"), "{text}");
    assert!(
        text.contains("source `cpy/CVACT01Y.cpy`; included at 2 sites"),
        "{text}"
    );
    for site in ["`cbl/ACCTUPDT.cbl:5` — COPY", "`cbl/ACCTVIEW.cbl:5` — COPY"] {
        assert!(text.contains(site), "{text}");
    }
    let copybook_at = text.find("**`cpy/CVACT01Y.cpy`**").expect(&text);
    assert!(text.contains("01  ACCOUNT-RECORD."), "{text}");
    for program in ["cbl/ACCTUPDT.cbl", "cbl/ACCTVIEW.cbl"] {
        let at = text.find(&format!("**`{program}`**")).expect(&text);
        assert!(at > copybook_at, "{text}");
    }
    assert!(text.contains("COPY CVACT01Y."), "{text}");
    assert!(text.contains("1 file pinned from the query"), "{text}");
    assert!(!text.contains("CBACT01C"), "{text}");
}

/// The binary run with its own state dir; dropping it stops any server the run started under that dir.
struct Binary {
    state: PathBuf,
}

impl Binary {
    fn command(&self, cwd: &Path) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ccting"));
        command
            .current_dir(cwd)
            .env("CCTING_STATE_DIR", &self.state)
            .env("CCTING_NO_WATCHDOG", "1")
            .env("CCTING_PPID_POLL_MS", "0")
            .env_remove("CCTING_NO_DAEMON")
            .env_remove(::server_core::allowlist::MCP_TOOLS_ENV);
        command
    }
}

impl Drop for Binary {
    fn drop(&mut self) {
        let _ = self
            .command(std::env::temp_dir().as_path())
            .args(["daemon", "--stop"])
            .output();
    }
}

fn context(repo: &IndexedRepo, query: &str) -> String {
    let binary = Binary {
        state: repo.root().join("state"),
    };
    let output = binary
        .command(repo.root())
        .arg("context")
        .arg(query)
        .arg("-p")
        .arg(repo.root())
        .args(["--format", "markdown"])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

// Fork :135-143: run the shipped `ccting context` command as a process, the path the fork reaches through buildContext.
#[test]
fn rit_cli_context_uses_the_same_missing_and_indexed_copybook_entry_points() {
    let mut files = COPYBOOK_PROJECT.to_vec();
    files.push(("TESTPROG.cbl", TESTPROG));
    let repo = IndexedRepo::new("copybook-cli-context", &files);
    let missing = context(&repo, "MYCOPYBOOK");
    assert!(
        missing.contains("EXEC SQL INCLUDE MYCOPYBOOK END-EXEC"),
        "{missing}"
    );
    let indexed = context(&repo, "CVACT01Y");
    assert!(indexed.contains("ACCOUNT-RECORD"), "{indexed}");
    assert!(indexed.contains("COPY CVACT01Y."), "{indexed}");
    assert!(!indexed.contains("CBACT01C"), "{indexed}");
}

// Fork :145-149: an explicit Function filter excludes Import even after graph expansion.
#[test]
fn rit_context_explicit_function_filter_keeps_copybook_imports_out() {
    let repo = IndexedRepo::new("copybook-function-filter", &[("TESTPROG.cbl", TESTPROG)]);
    let project = repo.project();
    let options = FindRelevantContextOptions {
        node_kinds: Some(vec![NodeKind::Function]),
        ..Default::default()
    };
    let context = find_relevant_context(&project, "MYCOPYBOOK", &options).unwrap();
    let imports: Vec<_> = context
        .subgraph
        .nodes()
        .iter()
        .filter(|node| node.kind == NodeKind::Import)
        .collect();
    assert!(imports.is_empty(), "{imports:?}");
}

// Fork :151-161: default context excludes TypeScript imports while explore renders the exported value.
#[test]
fn rit_context_and_explore_do_not_treat_typescript_imports_as_copybooks() {
    let repo = IndexedRepo::new(
        "copybook-typescript-import",
        &[
            (
                "main.ts",
                "import { CVACT01Y } from './lib';\nexport function run() { return CVACT01Y; }\n",
            ),
            ("lib.ts", "export const CVACT01Y = 1;\n"),
        ],
    );
    let project = repo.project();
    let context = find_relevant_context(&project, "CVACT01Y ./lib", &Default::default()).unwrap();
    let imports: Vec<_> = context
        .subgraph
        .nodes()
        .iter()
        .filter(|node| node.kind == NodeKind::Import)
        .collect();
    assert!(imports.is_empty(), "{imports:?}");
    let text = explore(&repo, json!({"query": "CVACT01Y"}));
    assert!(!text.contains("COBOL copybook"), "{text}");
    assert!(text.contains("export const CVACT01Y = 1;"), "{text}");
}
