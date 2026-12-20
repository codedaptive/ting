//! `SearchIndex`: a real index and its search sidecar in a temp folder, searched through `search_nodes`.

use std::path::PathBuf;

use ::shared::test_support::TempDir;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::store::Store;
use ::store::StoreBatch;
use ::search::search::corpus::SearchReader;
use ::search::search::corpus::SearchWriter;
use ::search::search::rank::search_nodes;
use ::search::search::rank::NodeCatalog;
use ::search::search::rank::SearchOptions;
use ::search::search::rank::SearchResult;

/// A node of `kind` named `name` in `file`, qualified `qualified`, with the fields search does not read filled in.
pub fn sym(id: &str, kind: NodeKind, name: &str, qualified: &str, file: &str) -> Node {
    Node {
        id: id.into(),
        kind,
        name: name.into(),
        qualified_name: qualified.into(),
        file_path: file.into(),
        language: Language::Typescript,
        start_line: 1,
        end_line: 2,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 1,
    }
}

/// An index holding some nodes, its sidecar's writer and reader, and the catalog the searches keep.
pub struct SearchIndex {
    pub dir: TempDir,
    pub store: Store,
    pub writer: SearchWriter,
    pub reader: Option<SearchReader>,
    pub catalog: NodeCatalog,
}

impl SearchIndex {
    /// Write `nodes` (row order is list order; one batch per run of one file's nodes), then rebuild the sidecar from
    /// them when `sidecar` (else the sidecar has no corpus and the search runs as the fork without FTS5).
    pub fn new(label: &str, nodes: &[Node], sidecar: bool) -> SearchIndex {
        let dir = TempDir::new(label);
        let path = dir.join(::store::location::DATABASE_FILENAME);
        let writer = Store::open_writer(&path).expect("open the writer");
        for run in nodes.chunk_by(|a, b| a.file_path == b.file_path) {
            write(&writer, run);
        }
        writer.close().expect("close the writer");
        let mut search_writer = SearchWriter::open(&path).expect("open the sidecar writer");
        if sidecar {
            search_writer.rebuild(nodes).expect("rebuild the sidecar");
        }
        SearchIndex {
            reader: SearchReader::open(&path).expect("open the sidecar"),
            store: Store::open_reader(&path).expect("open the reader"),
            writer: search_writer,
            catalog: NodeCatalog::default(),
            dir,
        }
    }

    /// The index file.
    pub fn db(&self) -> PathBuf {
        self.dir.join(::store::location::DATABASE_FILENAME)
    }

    /// `search_nodes` with `options`.
    pub fn search(&mut self, query: &str, options: &SearchOptions) -> Vec<SearchResult> {
        search_nodes(
            &self.store,
            &mut self.catalog,
            &mut self.reader,
            query,
            options,
        )
        .expect("search")
    }

    /// The names `search_nodes` returns at `limit` and `offset`.
    pub fn names(&mut self, query: &str, limit: usize, offset: usize) -> Vec<String> {
        let options = SearchOptions {
            limit,
            offset,
            ..SearchOptions::default()
        };
        self.search(query, &options)
            .into_iter()
            .map(|r| r.node.name)
            .collect()
    }

    /// Replace the nodes of the file `path` with `nodes` in the store, then in the sidecar, as a sync does.
    pub fn replace_file(&mut self, path: &str, nodes: &[Node]) {
        let writer = Store::open_writer(&self.db()).expect("open the writer");
        writer
            .delete_file_rows(path)
            .expect("delete the file's rows");
        write(&writer, nodes);
        writer.close().expect("close the writer");
        self.writer.begin().expect("begin");
        self.writer.replace_file(path, nodes).expect("replace_file");
        self.writer.commit().expect("commit");
    }
}

fn write(store: &Store, nodes: &[Node]) {
    let batch = StoreBatch {
        nodes,
        edges: &[],
        references: &[],
        files: &[],
    };
    store.write_batch(&batch).expect("write a file's rows");
}

#[test]
fn zit_a_two_layer_view_scores_as_one_index_over_the_same_tree() {
    use ::store::location::database_path;
    use ::store::{FileWrites, LayeredStore};
    use ::tool_support::project::IndexedProject;
    use crate::project::file;

    let dir = TempDir::new("merged-search-totals");
    let base = dir.path.join("base");
    let overlay = dir.path.join("overlay");
    let synced = dir.path.join("synced");
    std::fs::create_dir_all(&overlay).unwrap();

    let mut retained = sym("retained", NodeKind::Function, "alpha", "alpha", "kept.ts");
    retained.docstring = Some("quartz".into());
    let mut added = sym("added", NodeKind::Function, "beta", "beta", "changed.ts");
    added.docstring = Some("quartz one two three four five six seven eight nine ten".into());
    let mut base_nodes = vec![
        retained.clone(),
        sym("old", NodeKind::Function, "old", "old", "changed.ts"),
    ];
    for n in 0..40 {
        let mut node = sym(&format!("removed-{n}"), NodeKind::Function, "filler", "filler", "deleted.ts");
        node.docstring = Some("many tokens in this discarded document to change the corpus length".into());
        base_nodes.push(node);
    }
    let final_nodes = vec![retained, added.clone()];
    for (root, nodes, files) in [
        (&base, &base_nodes, vec![file("kept.ts"), file("changed.ts"), file("deleted.ts")]),
        (&synced, &final_nodes, vec![file("kept.ts"), file("changed.ts")]),
    ] {
        let db = database_path(root);
        let store = Store::open_writer(&db).unwrap();
        write(&store, nodes);
        store.write_batch(&StoreBatch { nodes: &[], edges: &[], references: &[], files: &files }).unwrap();
        store.close().unwrap();
        let mut search = SearchWriter::open(&db).unwrap();
        search.rebuild(nodes).unwrap();
        let revision = Store::open_reader(&db).unwrap().content_revision().unwrap();
        search.stamp_content_revision(revision).unwrap();
    }

    let mut changed = file("changed.ts");
    changed.content_hash = "changed-overlay".into();
    let layer = LayeredStore::create(
        &database_path(&overlay),
        Box::new(Store::open_reader(&database_path(&base)).unwrap()),
    ).unwrap();
    layer.replace_file_rows(
        &["changed.ts"],
        &StoreBatch { nodes: &[added], edges: &[], references: &[], files: &[changed] },
    ).unwrap();
    layer.delete_file_rows("deleted.ts").unwrap();
    drop(layer);

    let view = IndexedProject::open_overlay(&overlay, &[base]).unwrap();
    let oracle = IndexedProject::open(&synced).unwrap();
    let actual = view.context_search_nodes("quartz", &[], 10).unwrap();
    let expected = oracle.context_search_nodes("quartz", &[], 10).unwrap();
    assert_eq!(expected.len(), 2);
    assert_eq!(
        actual.iter().map(|hit| &hit.node.id).collect::<Vec<_>>(),
        expected.iter().map(|hit| &hit.node.id).collect::<Vec<_>>()
    );
    for (actual, expected) in actual.iter().zip(&expected) {
        assert!(
            (actual.score - expected.score).abs() <= 1e-9,
            "{}: overlay score {} != single-index score {}",
            actual.node.id, actual.score, expected.score
        );
    }
}
