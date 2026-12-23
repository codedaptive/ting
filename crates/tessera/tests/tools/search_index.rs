use std::path::{Path, PathBuf};

use super::indexed_repo::fixture_slot::{fixture_slot, FixtureSlot};
use super::project::file;
use ::store::location::database_path;
use ::store::{FileWrites, IndexLayer, LayeredStore, OverlayBase};
use ::tool_support::project::IndexedProject;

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

pub struct SearchIndex {
    pub dir: TempDir,
    pub store: Store,
    pub writer: SearchWriter,
    pub reader: Option<SearchReader>,
    pub catalog: NodeCatalog,
    _slot: FixtureSlot<'static>,
}

impl SearchIndex {
    pub fn new(label: &str, nodes: &[Node], sidecar: bool) -> SearchIndex {
        let slot = fixture_slot();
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
            _slot: slot,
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

fn plain_index(root: &Path, nodes: &[Node], paths: &[&str]) {
    let db = database_path(root);
    let store = Store::open_writer(&db).unwrap();
    write(&store, nodes);
    let files = paths.iter().map(|path| file(path)).collect::<Vec<_>>();
    store.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
    store.fill_search_counts().unwrap();
    store.close().unwrap();
    let mut search = SearchWriter::open(&db).unwrap();
    search.rebuild(nodes).unwrap();
    let revision = Store::open_reader(&db).unwrap().content_revision().unwrap();
    search.stamp_content_revision(revision).unwrap();
}

fn quartz_stack(root: &Path, with_middle: bool) -> (LayeredStore, Vec<PathBuf>, Vec<Node>) {
    let base = root.join("base");
    let overlay = root.join("overlay");
    std::fs::create_dir_all(&overlay).unwrap();

    let mut retained = sym("retained", NodeKind::Function, "alpha", "alpha", "kept.ts");
    retained.docstring = Some("quartz".into());
    let mut added = sym("added", NodeKind::Function, "beta", "beta", "changed.ts");
    added.docstring = Some("quartz one two three four five six seven eight nine ten".into());
    let mut base_nodes = vec![
        retained,
        sym("old", NodeKind::Function, "old", "old", "changed.ts"),
    ];
    for n in 0..40 {
        let mut node = sym(&format!("removed-{n}"), NodeKind::Function, "filler", "filler", "deleted.ts");
        node.docstring = Some("many tokens in this discarded document to change the corpus length".into());
        base_nodes.push(node);
    }
    plain_index(&base, &base_nodes, &["kept.ts", "changed.ts", "deleted.ts"]);
    let mut below: Box<dyn OverlayBase> = Box::new(Store::open_reader(&database_path(&base)).unwrap());
    let mut bases = vec![base];
    if with_middle {
        let middle = root.join("middle");
        std::fs::create_dir_all(&middle).unwrap();
        below = Box::new(LayeredStore::create(&database_path(&middle), below).unwrap());
        bases.insert(0, middle);
    }
    base_nodes[1] = added.clone();
    let mut changed = file("changed.ts");
    changed.content_hash = "changed-overlay".into();
    let layer = LayeredStore::create(&database_path(&overlay), below).unwrap();
    layer.replace_file_rows(
        &["changed.ts"],
        &StoreBatch { nodes: &[added], edges: &[], references: &[], files: &[changed] },
    ).unwrap();
    (layer, bases, base_nodes)
}

fn assert_quartz_scores(view: &IndexedProject, synced: &Path, label: &str) {
    let oracle = IndexedProject::open(synced).unwrap();
    let actual = view.context_search_nodes("quartz", &[], 10).unwrap();
    let expected = oracle.context_search_nodes("quartz", &[], 10).unwrap();
    assert_eq!(expected.len(), 2, "{label}");
    assert_eq!(
        actual.iter().map(|hit| &hit.node.id).collect::<Vec<_>>(),
        expected.iter().map(|hit| &hit.node.id).collect::<Vec<_>>(),
        "{label}"
    );
    for (actual, expected) in actual.iter().zip(&expected) {
        assert!(
            (actual.score - expected.score).abs() <= 1e-9,
            "{label}: {}: overlay score {} != single-index score {}",
            actual.node.id, actual.score, expected.score
        );
    }
}

#[test]
fn zit_a_two_layer_view_scores_as_one_index_over_the_same_tree() {
    let dir = TempDir::new("merged-search-totals");
    let (layer, bases, nodes) = quartz_stack(&dir.path, false);
    let synced = dir.path.join("synced");
    plain_index(&synced, &nodes[..2], &["kept.ts", "changed.ts"]);
    layer.delete_file_rows("deleted.ts").unwrap();
    drop(layer);
    let view = IndexedProject::open_overlay(&dir.path.join("overlay"), &bases).unwrap();
    assert_quartz_scores(&view, &synced, "two layers");
}

#[test]
fn zit_warm_view_refreshes_search_totals_after_top_or_middle_writes() {
    for (label, with_middle) in [("top", false), ("middle", true)] {
        let dir = TempDir::new(label);
        let top = dir.path.join("overlay");
        let (layer, bases, nodes) = quartz_stack(&dir.path, with_middle);
        drop(layer);
        let before = dir.path.join("before");
        let after = dir.path.join("after");
        plain_index(&before, &nodes, &["kept.ts", "changed.ts", "deleted.ts"]);
        plain_index(&after, &nodes[..2], &["kept.ts", "changed.ts"]);
        let view = IndexedProject::open_overlay(&top, &bases).unwrap();
        assert_quartz_scores(&view, &before, &format!("{label} before"));

        let bottom = Store::open_reader(&database_path(bases.last().unwrap())).unwrap();
        let moving = if with_middle { &bases[0] } else { &top };
        let writer = LayeredStore::open(&database_path(moving), Box::new(bottom)).unwrap();
        writer.delete_file_rows("deleted.ts").unwrap();
        if with_middle {
            let revision = writer.content_revision().unwrap();
            let upper = LayeredStore::open(&database_path(&top), Box::new(writer)).unwrap();
            upper.write_batch_pinned(&StoreBatch::default(), revision).unwrap();
        }
        assert_quartz_scores(&view, &after, &format!("{label} after"));
    }
}
