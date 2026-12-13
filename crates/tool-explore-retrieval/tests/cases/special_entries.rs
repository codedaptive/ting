use shared::{Edge, EdgeKind, FileRecord, Language, Node, NodeKind};
use tool_explore_retrieval::*;
use tool_support_project::test_project::{file_record, node, TestProject};

// The special channel (exact Han filenames, named COBOL copybooks) through the public entry point. The fork reads an
// unset node-kind option as no restriction on these channels, a non-empty list as a restriction, and an empty list as
// no restriction. Default options leave the kind option unset: ordinary retrieval uses high-value kinds, while both
// special channels remain available. Explicitly supplying that same high-value list excludes File and Import.

/// A File node named by its basename, as the indexer writes it, with the path as its id.
fn file_node(id: &str, path: &str, language: Language) -> Node {
    let name = path.rsplit('/').next().unwrap();
    Node { name: name.into(), ..node(id, NodeKind::File, path, language) }
}

/// A project of one File row per `(path, language)`, the path as the node id.
fn file_project(label: &str, files: &[(&str, Language)]) -> TestProject {
    let nodes: Vec<Node> = files.iter().map(|&(path, language)| file_node(path, path, language)).collect();
    let records: Vec<FileRecord> = files.iter().map(|&(path, language)| file_record(path, language, 1)).collect();
    TestProject::with_rows(label, &nodes, &[], &records, false)
}

/// `cpy/CVACT01Y.cpy` holding one record declaration, and one program that includes it.
fn copybook_project(label: &str) -> TestProject {
    let nodes = [
        file_node("cpy/CVACT01Y.cpy", "cpy/CVACT01Y.cpy", Language::Cobol),
        Node {
            name: "ACCOUNT-RECORD".into(),
            ..node("account-record", NodeKind::Variable, "cpy/CVACT01Y.cpy", Language::Cobol)
        },
        file_node("cbl/ACCTUPDT.cbl", "cbl/ACCTUPDT.cbl", Language::Cobol),
        Node {
            name: "CVACT01Y".into(),
            ..node("include-updt", NodeKind::Import, "cbl/ACCTUPDT.cbl", Language::Cobol)
        },
    ];
    let edges = [Edge {
        source: "cpy/CVACT01Y.cpy".into(),
        target: "account-record".into(),
        kind: EdgeKind::Contains,
        metadata: None,
        line: None,
        column: None,
        provenance: None,
    }];
    let files =
        [file_record("cpy/CVACT01Y.cpy", Language::Cobol, 2), file_record("cbl/ACCTUPDT.cbl", Language::Cobol, 2)];
    TestProject::with_rows(label, &nodes, &edges, &files, false)
}

#[path = "special_entries_matches.rs"]
mod matches;
