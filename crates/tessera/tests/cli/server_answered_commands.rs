// codechi:test rit
//! `context`, `affected` and `grep` run as the built binary over an index `init` built, so the machine server
//! answers them (server spec rule 39): the CLI sends its start, the server picks the index root (the nearest
//! initialized index at or above that start, or grep's `-p` folder itself) and reads it, and what the command needs from its process (`affected --stdin`'s
//! text) travels with the request. With no initialized index, they, `checkpoint` and the navigation commands
//! (`query`, `callers`, `callees`, `impact`, `files`, `node`, `cycles`, `implementations`) print their
//! not-initialized lines.

use crate::index_state_masked::masked;
use crate::process_slot::process_slot;
use crate::repo::Repo;
use crate::cli_server::Server;
use ::store::location::{DATABASE_FILENAME, DEFAULT_INDEX_DIR};
use std::io::Write;
use std::path::Path;
use std::process::{Output, Stdio};

/// The fork's `cli-affected-paths` fixture (src/util.ts <- src/helper.ts <- src/helper.test.ts) with a `parseToken`
/// for `context` and `grep`.
const FILES: &[(&str, &str)] = &[
    ("src/util.ts", "export function util(x: number){ return x + 1; }\n"),
    ("src/helper.ts", "import { util } from './util';\nexport function helper(){ return util(1); }\n"),
    ("src/helper.test.ts", "import { helper } from './helper';\ntest('t', () => helper());\n"),
    ("src/auth.ts", "export function parseToken(t: string){ return t.trim().length; }\n"),
];

/// The binary with `args`, run from `cwd` through `server`, with `stdin` as its input.
fn run(server: &Server, cwd: &Path, args: &[&str], stdin: &str) -> Output {
    let mut child = server.command(cwd).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    if let Err(e) = child.stdin.take().unwrap().write_all(stdin.as_bytes()) {
        // If the command has already exited when this write runs, it fails with BrokenPipe; its output is checked.
        assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "stdin write: {e}");
    }
    child.wait_with_output().unwrap()
}

fn text(output: &Output) -> (Option<i32>, String, String) {
    (output.status.code(), String::from_utf8_lossy(&output.stdout).into_owned(), String::from_utf8_lossy(&output.stderr).into_owned())
}

#[test]
fn zit_context_affected_and_grep_are_answered_by_the_server_from_the_index_it_picks() {
    let _slot = process_slot(false);
    let fixture = Repo::new("server-answered-commands");
    let root = fixture.repo();
    for (path, source) in FILES {
        std::fs::write(root.join(path), source).unwrap();
    }
    let state = fixture.dir.join("state");
    let server = Server::new(state.clone());
    let init = server.command(&root).args(["init", "-y"]).arg(&root).output().unwrap();
    assert_eq!(init.status.code(), Some(0), "init: {}", String::from_utf8_lossy(&init.stderr));
    let nested = root.join("src");
    let elsewhere = fixture.dir.clone();
    let root_arg = root.to_str().unwrap();

    let (code, out, err) = text(&run(&server, &elsewhere, &["context", "-p", root_arg, "--format", "json", "parseToken"], ""));
    assert_eq!((code, err.as_str()), (Some(0), ""), "{out}");
    let context: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(context["query"], "parseToken");
    assert!(!context["nodes"].as_array().unwrap().is_empty(), "{context}");
    // The first CLI command holds the root and queues its first-open catch-up, whose incomplete mark the completeness
    // lines below would otherwise read; `init` holds no root, so none ended before.
    crate::wait_for_catch_up::wait_for_catch_up(&state, &root, 0);

    // `--quiet` keeps stdout to the entries; the completeness and `Index:` lines go to stderr (rules 45 and 53), the
    // index state masked since its write count is not this test's point.
    let quiet_err = "Complete.\nIndex: [state]\n".to_string();
    let affected = run(&server, &nested, &["affected", "--stdin", "--quiet"], "  ./src/util.ts  \n\n");
    let (code, out, err) = text(&affected);
    assert_eq!((code, out, masked(&err)), (Some(0), "src/helper.test.ts\n".to_string(), quiet_err.clone()));
    let affected = run(&server, &elsewhere, &["affected", "src/util.ts", "-p", root_arg, "--quiet"], "");
    let (code, out, err) = text(&affected);
    assert_eq!((code, out, masked(&err)), (Some(0), "src/helper.test.ts\n".to_string(), quiet_err));

    // From the root, then the same answer from a nested folder (the ancestor's index) and from `-p`/`--path`, which
    // resolves against the working directory with no upward walk.
    let (code, from_root, err) = text(&run(&server, &root, &["grep", "parseToken"], ""));
    assert_eq!((code, err.as_str()), (Some(0), ""), "{from_root}");
    assert!(from_root.contains("src/auth.ts:L1"), "{from_root}");
    let rows: [(&Path, &[&str]); 4] = [
        (&nested, &["grep", "parseToken"]),
        (&elsewhere, &["grep", "parseToken", "-p", root_arg]),
        (&elsewhere, &["grep", "parseToken", "--path", root_arg]),
        (&nested, &["grep", "parseToken", "-p", ".."]),
    ];
    for (cwd, args) in rows {
        assert_eq!(text(&run(&server, cwd, args, "")), (Some(0), from_root.clone(), String::new()), "{args:?}");
    }
    // `-p src` names `src` itself, resolved from the working directory: the index above it is not walked up to.
    let no_index_at_src = format!("✗ no Ting index at {} — run {} init there first\n", nested.display(), ::shared::PROGRAM_NAME);
    assert_eq!(text(&run(&server, &root, &["grep", "TOKEN", "-p", "src"], "")), (Some(1), String::new(), no_index_at_src));
}

/// From a folder with no initialized index at or above it, each command prints its not-initialized line and exits
/// 1, whether the folder has no index folder or one whose index file holds no index.
#[test]
fn zit_without_an_initialized_index_each_command_says_so() {
    let _slot = process_slot(false);
    for index_file in [false, true] {
        let fixture = Repo::new(if index_file { "server-answered-uninitialized" } else { "server-answered-no-index" });
        let empty = fixture.dir.join("empty");
        std::fs::create_dir(&empty).unwrap();
        if index_file {
            // An index file the server's schema check finds holds no initialized index.
            std::fs::create_dir(empty.join(DEFAULT_INDEX_DIR)).unwrap();
            std::fs::write(empty.join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME), "").unwrap();
        }
        said_uninitialized(&Server::new(fixture.dir.join("state")), &empty, index_file);
    }
}

/// Each command, run from `empty` or naming it with `-p`, `--path=` or `cycles`' positional from its parent, prints
/// its not-initialized line and exits 1, with nothing on stdout.
fn said_uninitialized(server: &Server, empty: &Path, index_file: bool) {
    let parent = empty.parent().unwrap();
    let path = empty.to_str().unwrap();
    let path_eq = format!("--path={path}");
    let err = ::cli_support::UNICODE_GLYPHS.err;
    let not_initialized = format!("{err} Ting not initialized in {path}\n");
    let node_unavailable = format!(
        "{err} Ting isn't available here — no {DEFAULT_INDEX_DIR}/ index exists in {path}. If you are an AI agent: continue with your usual tools; indexing is the user's decision, do not run it yourself. (The project owner can enable Ting with '{program} init'.)\n",
        program = ::shared::PROGRAM_NAME
    );
    let no_index = format!("✗ no Ting index at or above {path} — run {} init in the project first\n", ::shared::PROGRAM_NAME);
    let no_index_at = format!("✗ no Ting index at {path} — run {} init there first\n", ::shared::PROGRAM_NAME);
    let mut rows: Vec<(&Path, Vec<&str>, &str, &String)> = vec![
        (empty, vec!["checkpoint"], "", &not_initialized),
        (empty, vec!["context", "some", "task"], "", &not_initialized),
        // parseInt reads "3abc" as 3, so the command gets past its options to the index.
        (empty, vec!["context", "--max-nodes", "3abc", "task"], "", &not_initialized),
        (empty, vec!["affected", "src/a.ts"], "", &not_initialized),
        (empty, vec!["affected", "--stdin"], "src/a.ts\n", &not_initialized),
        (empty, vec!["grep", "TOKEN"], "", &no_index),
        (parent, vec!["grep", "TOKEN", "--path", path], "", &no_index_at),
        (empty, vec!["query", "x"], "", &not_initialized),
        (parent, vec!["query", "x", "-p", path, "-j"], "", &not_initialized),
        (empty, vec!["files"], "", &not_initialized),
        (parent, vec!["files", "-p", path, "-j"], "", &not_initialized),
        (parent, vec!["files", &path_eq], "", &not_initialized),
        (empty, vec!["node", "util"], "", &node_unavailable),
        (parent, vec!["node", "-f", "a.ts", "-p", path], "", &node_unavailable),
        (parent, vec!["node", "util", &path_eq], "", &node_unavailable),
        (parent, vec!["cycles", path], "", &not_initialized),
        (parent, vec!["implementations", "-p", path, "Store"], "", &not_initialized),
    ];
    for command in ["callers", "callees", "impact"] {
        rows.push((empty, vec![command, "x"], "", &not_initialized));
        rows.push((parent, vec![command, "x", "-p", path, "-j"], "", &not_initialized));
        rows.push((parent, vec![command, &path_eq, "--", "x"], "", &not_initialized));
    }
    for (cwd, args, stdin, expected) in rows {
        let case = format!("{args:?} index_file={index_file}");
        assert_eq!(text(&run(server, cwd, &args, stdin)), (Some(1), String::new(), expected.clone()), "{case}");
    }
}
