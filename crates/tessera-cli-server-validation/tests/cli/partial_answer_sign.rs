//! CLI answers over a real index and a full or sparse git working copy. Every fixture's index is settled against disk
//! (`settle_index`) once its sources are written and committed, and after every `sparse-checkout set inside`,
//! because the partial sign follows the index state. The routed fixtures record `outside/b.rs`; the others commit it
//! and remove it from disk, so no fixture has an unrecorded source file on disk. The catch-up the
//! server's builder runs when a tool-form call first holds the root then re-extracts nothing, but it still runs a
//! job, so each server is primed with `suspects` and each answer is read after the builder's catch-up-end line for
//! the root. Read-only rows share a server until the checkout changes. Every
//! answer's index state is compared masked (`index_state_masked`), which is not this file's point.
//!
//! The sparse answers of `callers`, `impact` and `orphans`, which judge nodes, also count the paths the sparse folder
//! does not hold as `not-indexed` (server spec rule 46), so each is compared with the full answer plus that reason
//! (`with_not_indexed_line`, `with_not_indexed_json`).
mod completeness;
use completeness::*;
mod comparison;
use comparison::*;
mod outside;
use outside::*;
mod hooks;
use hooks::*;
mod rows;

use crate::cli_server::Server;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::index_state_masked::{masked, masked_json};
use crate::settle_index::settle_index;
use ::cli_support_terminal::UNICODE_GLYPHS;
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
        file.content_hash = ::source_model::hash_content(source);
        file.size = source.len() as u64;
    }
    let mut files = vec![file];
    if routed {
        // The server catches up held roots, so both file records must match disk.
        let source = "pub fn beta() {}\n";
        let mut file = file_record("outside/b.rs", Language::Rust, 0);
        file.content_hash = ::source_model::hash_content(source);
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

/// A server outside the fixture root so writes to its state never wake the watcher.
fn primed(root: &Path) -> Server {
    let server = Server::outside_root();
    crate::cli_server::started(&server, root, root, &["suspects", "-p", root.to_str().unwrap()]);
    server
}

fn run(root: &Path, command: &str, args: &[&str]) -> Answer {
    let _slot = crate::process_slot::process_slot(false);
    query(&primed(root), root, command, args)
}

fn query(server: &Server, root: &Path, command: &str, args: &[&str]) -> Answer {
    let project = ["-p", root.to_str().unwrap()];
    let output = server.command(root).arg(command).args(args).args(project).output().unwrap();
    Answer {
        code: output.status.code().unwrap(),
        out: String::from_utf8(output.stdout).unwrap(),
        err: String::from_utf8(output.stderr).unwrap(),
    }
}
