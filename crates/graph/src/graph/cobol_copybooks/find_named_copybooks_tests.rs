// codechi:test zit
//! `find_named_copybooks`: the derivation explore-cobol-copybook.test.ts exercises through explore, over the
//! graph its fixtures index to.

use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind as K;
use crate::graph::cobol_copybooks::find_named_copybooks;
use crate::graph::reader::InMemoryGraph;
use crate::graph::test_support::edge;
use crate::graph::test_support::file;
use crate::graph::test_support::node;

/// COPYBOOK_PROJECT plus TESTPROG.cbl: CVACT01Y.cpy COPY'd by two programs, CBACT01C.cbl one edit away and
/// including nothing, COACTUPC.cbl a program named like a member, and an EXEC SQL INCLUDE of an unindexed member.
fn cobol_project() -> InMemoryGraph {
    let cob = Language::Cobol;
    let f = |path: &str| {
        let name = path.rsplit('/').next().unwrap();
        node(&format!("file:{path}"), K::File, name, path, path, cob, 1)
    };
    let program = |id: &str, path: &str, line| node(id, K::Function, id, id, path, cob, line);
    let include = |id: &str, member: &str, path: &str, line| {
        node(id, K::Import, member, member, path, cob, line)
    };
    let nodes = vec![
        f("cpy/CVACT01Y.cpy"),
        f("cbl/ACCTUPDT.cbl"),
        f("cbl/ACCTVIEW.cbl"),
        f("cbl/CBACT01C.cbl"),
        f("cbl/COACTUPC.cbl"),
        f("TESTPROG.cbl"),
        program("ACCTUPDT", "cbl/ACCTUPDT.cbl", 2),
        program("ACCTVIEW", "cbl/ACCTVIEW.cbl", 2),
        include("inc:view", "CVACT01Y", "cbl/ACCTVIEW.cbl", 5),
        include("inc:updt", "CVACT01Y", "cbl/ACCTUPDT.cbl", 5),
        include("inc:test", "MYCOPYBOOK", "TESTPROG.cbl", 6),
    ];
    let edges = vec![
        edge(
            "ACCTUPDT",
            "file:cpy/CVACT01Y.cpy",
            EdgeKind::Imports,
            Some(5),
        ),
        edge(
            "ACCTVIEW",
            "file:cpy/CVACT01Y.cpy",
            EdgeKind::Imports,
            Some(5),
        ),
    ];
    let files = [
        "cpy/CVACT01Y.cpy",
        "cbl/ACCTUPDT.cbl",
        "cbl/ACCTVIEW.cbl",
        "cbl/CBACT01C.cbl",
        "cbl/COACTUPC.cbl",
        "TESTPROG.cbl",
    ]
    .iter()
    .map(|p| file(p, cob))
    .collect();
    InMemoryGraph::new(nodes, edges, files)
}

#[test]
fn an_indexed_copybook_has_its_file_and_every_include_in_file_order() {
    let named = find_named_copybooks(&cobol_project(), "CVACT01Y");
    assert_eq!(named.len(), 1);
    assert_eq!(named[0].member, "CVACT01Y");
    let files: Vec<&str> = named[0]
        .files
        .iter()
        .map(|n| n.file_path.as_str())
        .collect();
    assert_eq!(files, ["cpy/CVACT01Y.cpy"]);
    let includes: Vec<&str> = named[0].includes.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(includes, ["inc:updt", "inc:view"]);
}

#[test]
fn an_unindexed_member_has_include_sites_and_no_file() {
    let named = find_named_copybooks(&cobol_project(), "mycopybook");
    assert_eq!(named.len(), 1);
    assert!(named[0].files.is_empty());
    assert_eq!(named[0].includes[0].file_path, "TESTPROG.cbl");
}

#[test]
fn a_program_is_not_a_copybook_and_a_near_name_is_nothing() {
    assert!(find_named_copybooks(&cobol_project(), "COACTUPC").is_empty());
    assert!(find_named_copybooks(&cobol_project(), "CBACT01").is_empty());
}

#[test]
fn a_project_without_cobol_answers_nothing() {
    let ts = Language::Typescript;
    let g = InMemoryGraph::new(
        vec![node(
            "imp",
            K::Import,
            "CVACT01Y",
            "CVACT01Y",
            "main.ts",
            ts,
            1,
        )],
        vec![],
        vec![file("main.ts", ts)],
    );
    assert!(find_named_copybooks(&g, "CVACT01Y").is_empty());
}
