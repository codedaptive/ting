// codechi:test rit
//! The reads the tools and resolve lanes asked for, through a reader on a reopened file: `nodes_by_kind`,
//! `cobol_files_by_stem`, `references_from`, `references_from_nodes`; and `delete_references_by_row_id` on the writer.

use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::store::HideCauses;
use ::store::Store;
use ::store::StoreBatch;

use crate::rows::{node, reference};
use crate::temp_dir::TempDir;

fn shaped(id: &str, name: &str, path: &str, kind: NodeKind, language: Language) -> Node {
    Node {
        kind,
        language,
        ..node(id, name, path, 1)
    }
}

/// Writes nodes of several kinds, files and name cases, and references of several kinds from two nodes, then
/// closes the writer.
fn write_and_close(dir: &TempDir) {
    let nodes = [
        shaped(
            "f-up",
            "COPYA.CPY",
            "cpy/COPYA.CPY",
            NodeKind::File,
            Language::Cobol,
        ),
        shaped(
            "f-lo",
            "copya.cbl",
            "src/copya.cbl",
            NodeKind::File,
            Language::Cobol,
        ),
        shaped(
            "f-rs",
            "copya.rs",
            "src/copya.rs",
            NodeKind::File,
            Language::Rust,
        ),
        node("m2", "Run", "src/b.rs", 4),
        node("m1", "run", "src/a.rs", 7),
    ];
    let mut extends = reference("m1", "Base", "src/a.rs");
    extends.reference_kind = ReferenceKind::Edge(EdgeKind::Extends);
    let references = [
        reference("m1", "zip", "src/a.rs"),
        extends,
        reference("m1", "apply", "src/a.rs"),
        reference("m2", "apply", "src/b.rs"),
    ];
    let writer = Store::open_writer(&dir.index()).expect("open the writer");
    writer
        .write_batch(&StoreBatch {
            nodes: &nodes,
            references: &references,
            ..StoreBatch::default()
        })
        .expect("write");
    writer.close().expect("close");
}

fn ids(nodes: Vec<Node>) -> Vec<String> {
    nodes.into_iter().map(|n| n.id).collect()
}

#[test]
fn a_reader_sees_the_new_reads_in_their_orders() {
    let dir = TempDir::new("tools-reads");
    write_and_close(&dir);
    let reader = Store::open_reader(&dir.index()).expect("open a reader");

    assert_eq!(
        ids(reader.nodes_by_kind(NodeKind::Method).expect("read")),
        ["m1", "m2"]
    );
    assert_eq!(
        ids(reader.cobol_files_by_stem("CopyA").expect("read")),
        ["f-up", "f-lo"]
    );

    let calls = [ReferenceKind::Edge(EdgeKind::Calls)];
    let both = [calls[0], ReferenceKind::Edge(EdgeKind::Extends)];
    let names: Vec<String> = reader
        .references_from("m1", &both)
        .expect("read")
        .into_iter()
        .map(|r| r.reference_name)
        .collect();
    assert_eq!(names, ["Base", "apply", "zip"]);
    let sources: Vec<(String, String)> = reader
        .references_from_nodes(&["m2", "m1"], &calls)
        .expect("read")
        .into_iter()
        .map(|r| (r.from_node_id, r.reference_name))
        .collect();
    let expected = [("m1", "apply"), ("m1", "zip"), ("m2", "apply")];
    let expected: Vec<(String, String)> = expected
        .iter()
        .map(|&(f, n)| (f.into(), n.into()))
        .collect();
    assert_eq!(sources, expected);
}

#[test]
fn deleting_by_row_id_leaves_the_rest_for_the_next_read() {
    let dir = TempDir::new("tools-delete");
    write_and_close(&dir);
    let writer = Store::open_writer(&dir.index()).expect("reopen the writer");
    let calls = [ReferenceKind::Edge(EdgeKind::Calls)];
    let apply: Vec<i64> = writer
        .references_from("m1", &calls)
        .expect("read")
        .iter()
        .filter(|r| r.reference_name == "apply")
        .map(|r| r.row_id.expect("row id"))
        .collect();
    assert_eq!(
        writer.delete_references_by_row_id(&apply, &HideCauses::new()).expect("delete"),
        1
    );
    let left: Vec<(String, String)> = writer
        .references_from_nodes(&["m1", "m2"], &calls)
        .expect("read")
        .into_iter()
        .map(|r| (r.from_node_id, r.reference_name))
        .collect();
    let expected = [("m1", "zip"), ("m2", "apply")];
    let expected: Vec<(String, String)> = expected
        .iter()
        .map(|&(f, n)| (f.into(), n.into()))
        .collect();
    assert_eq!(left, expected);
}
