// codechi:test zit
//! The reads a search sidecar uses (the tools lane's search design, section 7): the node catalog in row order,
//! page by page, and the revision that says whether the sidecar still matches the store. Batches are written by
//! the writer and read by a second connection, as the builder and the server do.

use std::path::Path;

use ::shared::Language;
use ::shared::NodeKind;
use ::store::CatalogNode;
use ::store::Store;
use ::store::StoreBatch;

use crate::rows::{file, node};
use crate::temp_dir::TempDir;

fn write_file(store: &Store, path: &str, ids: &[&str]) -> Result<(), ::store::StoreError> {
    let nodes: Vec<_> = ids
        .iter()
        .zip(1..)
        .map(|(id, line)| node(id, &format!("name_{id}"), path, line))
        .collect();
    let files = [file(path, "h")];
    store
        .write_batch(&StoreBatch {
            nodes: &nodes,
            files: &files,
            ..StoreBatch::default()
        })
        .map(|_| ())
}

/// The whole catalog through `reader`, in pages of two.
fn catalog(reader: &Store) -> Vec<CatalogNode> {
    let (mut all, mut after) = (Vec::new(), 0);
    loop {
        let page = reader.node_catalog_after(after, 2).expect("a page");
        match page.last() {
            Some(last) => after = last.row_id,
            None => return all,
        }
        all.extend(page);
    }
}

/// Make any insert of node `id` abort, from a raw connection, so a batch holding it rolls back.
fn refuse_node(db: &Path, id: &str) {
    let raw = rusqlite::Connection::open(db).expect("a raw connection");
    raw.execute_batch(&format!(
        "CREATE TRIGGER refuse BEFORE INSERT ON nodes WHEN NEW.id = '{id}' \
         BEGIN SELECT RAISE(ABORT, 'refused'); END"
    ))
    .expect("create the trigger");
}

#[test]
fn a_reader_pages_the_catalog_in_row_order_and_sees_the_revision_move_per_commit() {
    let dir = TempDir::new("search-reads");
    let writer = Store::open_writer(&dir.index()).expect("open the writer");
    let reader = Store::open_reader(&dir.index()).expect("a second connection");
    assert_eq!(reader.revision().expect("revision"), 0);

    write_file(&writer, "b.rs", &["b1", "b2", "b3"]).expect("first batch");
    let first = reader.revision().expect("revision");
    write_file(&writer, "a.rs", &["a1", "a2"]).expect("second batch");
    assert_eq!(reader.revision().expect("revision"), first + 1);

    let read = catalog(&reader);
    let ids: Vec<&str> = read.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(
        ids,
        ["b1", "b2", "b3", "a1", "a2"],
        "insertion order, not path order"
    );
    assert_eq!(
        read[3],
        CatalogNode {
            row_id: read[3].row_id,
            id: "a1".into(),
            name: "name_a1".into(),
            qualified_name: "a.rs::name_a1".into(),
            kind: NodeKind::Method,
            language: Language::Rust,
            file_path: "a.rs".into(),
        }
    );
    let of_a: Vec<String> = reader
        .node_catalog_of_file("a.rs")
        .expect("one file")
        .into_iter()
        .map(|n| n.id)
        .collect();
    assert_eq!(of_a, ["a1", "a2"]);

    refuse_node(&dir.index(), "boom");
    assert!(write_file(&writer, "c.rs", &["c1", "boom"]).is_err());
    assert_eq!(
        reader.revision().expect("revision"),
        first + 1,
        "rolled back"
    );
    assert_eq!(
        catalog(&reader).len(),
        5,
        "nothing of the rolled-back batch"
    );

    writer.delete_file_rows("b.rs").expect("delete b.rs");
    write_file(&writer, "b.rs", &["b1"]).expect("rewrite b.rs");
    assert_eq!(reader.revision().expect("revision"), first + 3);
    let ids: Vec<String> = catalog(&reader).into_iter().map(|n| n.id).collect();
    assert_eq!(
        ids,
        ["a1", "a2", "b1"],
        "a rewritten file's nodes come last"
    );
}
