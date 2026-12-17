use shared_model::{EdgeKind, FileRecord, Language, Node, NodeKind};
use tool_explore_retrieval::*;
use graph_data::StoreBatch;
use graph_reader::contracts::rows::file;
use shared_model::fixtures::node;
use project_fake::FakeProject;

// The special channel (exact Han filenames, named COBOL copybooks) through the public entry point. The fork reads an
// unset node-kind option as no restriction on these channels, a non-empty list as a restriction, and an empty list as
// no restriction. Default options leave the kind option unset: ordinary retrieval uses high-value kinds, while both
// special channels remain available. Explicitly supplying that same high-value list excludes File and Import.

/// A File node named by its basename, as the indexer writes it, with the path as its id.
fn file_node(id: &str, path: &str, language: Language) -> Node {
    let name = path.rsplit('/').next().unwrap();
    node(id, NodeKind::File, name, id, path, language, 1)
}

/// A project of one File row per `(path, language)`, the path as the node id.
fn file_project(label: &str, files: &[(&str, Language)]) -> FakeProject {
    let nodes: Vec<Node> = files.iter().map(|&(path, language)| file_node(path, path, language)).collect();
    let records: Vec<FileRecord> = files.iter().map(|&(path, language)| FileRecord { node_count: 1, ..file(path, language) }).collect();
    FakeProject::with_rows(label, &StoreBatch { nodes: &nodes, files: &records, ..Default::default() }).unwrap()
}

/// `cpy/CVACT01Y.cpy` holding one record declaration, and one program that includes it.
fn copybook_project(label: &str) -> FakeProject {
    let nodes = [
        file_node("cpy/CVACT01Y.cpy", "cpy/CVACT01Y.cpy", Language::Cobol),
        node("account-record", NodeKind::Variable, "ACCOUNT-RECORD", "account-record", "cpy/CVACT01Y.cpy", Language::Cobol, 1),
        file_node("cbl/ACCTUPDT.cbl", "cbl/ACCTUPDT.cbl", Language::Cobol),
        node("include-updt", NodeKind::Import, "CVACT01Y", "include-updt", "cbl/ACCTUPDT.cbl", Language::Cobol, 1),
    ];
    let edges = [graph_reader::contracts::rows::edge(
        "cpy/CVACT01Y.cpy", "account-record", EdgeKind::Contains, None,
    )];
    let files =
        [FileRecord { node_count: 2, ..file("cpy/CVACT01Y.cpy", Language::Cobol) }, FileRecord { node_count: 2, ..file("cbl/ACCTUPDT.cbl", Language::Cobol) }];
    FakeProject::with_rows(label, &StoreBatch { nodes: &nodes, edges: &edges, files: &files, references: &[] }).unwrap()
}

#[path = "special_entries_matches.rs"]
mod matches;
