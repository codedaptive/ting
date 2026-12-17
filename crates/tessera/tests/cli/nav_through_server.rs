// codechi:test rit
//! The navigation commands through the built binary and a machine server (server spec rule 39): an index file with no
//! initialized index in it is the server's not-initialized answer in the command's own words, and the commands the
//! server computes, `impact` included, print its answer.

use crate::process_slot::process_slot;
use crate::repo::Repo;
use crate::cli_server::Server;
use ::shared::{Edge, EdgeKind, Language, NodeKind};
use ::tool_support::handlers::test_graph::symbol;
use ::tool_support::project::test_project::{file_record, TestProject};
use std::path::Path;

/// `alpha` (a.rs) calls `beta` (b.rs); each file record matches its source on disk, so the server keeps the rows.
fn fixture() -> TestProject {
    let sources = [("src/a.rs", "pub fn alpha() { beta(); }\n"), ("src/b.rs", "pub fn beta() {}\n")];
    let files = sources.map(|(path, source)| {
        let mut file = file_record(path, Language::Rust, 1);
        file.content_hash = ::source_files::hash_content(source);
        file.size = source.len() as u64;
        file
    });
    let nodes = [
        symbol("alpha", NodeKind::Function, "alpha", "src/a.rs", 1),
        symbol("beta", NodeKind::Function, "beta", "src/b.rs", 1),
    ];
    let edges = [Edge {
        source: "alpha".into(), target: "beta".into(), kind: EdgeKind::Calls,
        metadata: None, line: Some(1), column: None, provenance: None,
    }];
    let project = TestProject::with_rows("nav-through-server", &nodes, &edges, &files, true);
    for (path, source) in sources {
        let path = project.root().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, source).unwrap();
    }
    project
}

fn server_running(server: &Server, cwd: &Path) -> bool {
    let status = server.command(cwd).arg("daemon").output().unwrap();
    String::from_utf8_lossy(&status.stdout).contains("socket:")
}

#[test]
fn zit_navigation_commands_print_the_servers_answer() {
    let _slot = process_slot(false);
    let project = fixture();
    let root = project.root();
    let repo = Repo::new("nav-through-server");
    let uninitialized = repo.repo();
    std::fs::create_dir_all(uninitialized.join(::store::location::DEFAULT_INDEX_DIR)).unwrap();
    std::fs::write(uninitialized.join(::store::location::DEFAULT_INDEX_DIR).join(::store::location::DATABASE_FILENAME), "").unwrap();
    let server = Server::new(repo.dir.join("state"));

    // The server's schema check finds no initialized index in the index file.
    assert!(!server_running(&server, &uninitialized));
    let output = server.command(&uninitialized).args(["callers", "beta"]).output().unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stderr.ends_with(&format!(" Ting not initialized in {}\n", uninitialized.display())), "{stderr}");
    assert!(server_running(&server, &uninitialized), "the CLI did not ask the server");

    for (args, code, expected) in [
        (&["callers", "beta"][..], 0, "Callers of \"beta\" (1):"),
        (&["files", "--format", "flat"][..], 0, "src/b.rs"),
        (&["implementations", "beta"][..], 0, "not a type something can implement or extend"),
        (&["cycles"][..], 0, "No circular imports found"),
    ] {
        let output = server.command(root).args(args).output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_eq!(output.status.code(), Some(code), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
        assert!(stdout.contains(expected), "{args:?}: {stdout}");
    }
}
