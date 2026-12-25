// codechi:test rit
//! The search sidecar over real files in a temp folder, through the public surface: a rebuild then queries, a sync
//! seen after the reader's generation check, tombstones, a missing sidecar, a reader beside an open write batch, a
//! rebuild replacing a base a reader has open, a term in every node, and the `SearchSink` calls. The 20,000-node
//! measurement is `#[ignore]`d: run it with `CARGO_TEST_ARGS="--release -- --ignored --nocapture"`.

use std::time::Instant;

use ::shared::test_support::TempDir;
use ::shared::Node;
use ::shared::NodeKind as K;
use ::search::SearchSink;
use ::search::search::corpus::PhraseMatches;
use ::search::search::corpus::SearchReader;
use ::search::search::corpus::SearchWriter;
use ::store::location::search_index_file_path;

use crate::project::node;

fn func(id: &str, name: &str, file: &str) -> Node {
    node(id, K::Function, name, file, 1)
}

fn ids(reader: &mut SearchReader, phrase: &str) -> Vec<String> {
    let tokens: Vec<String> = phrase.split(' ').map(str::to_string).collect();
    reader.phrase_matches(&tokens, true).unwrap().ids
}

fn sidecar_with(tag: &str, nodes: &[Node]) -> (TempDir, SearchWriter, SearchReader) {
    let dir = TempDir::new(tag);
    let db = dir.join(::store::location::DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    writer.rebuild(nodes).unwrap();
    let reader = SearchReader::open(&search_index_file_path(&db)).unwrap().expect("a rebuilt sidecar");
    (dir, writer, reader)
}

#[test]
fn rit_a_rebuild_answers_phrases_and_prefixes() {
    let nodes = [
        func("n1", "parseQuery", "src/query.rs"),
        func("n2", "parse_query", "src/query.rs"),
        func("n3", "render", "src/view.rs"),
    ];
    let (_dir, _writer, mut reader) = sidecar_with("sidecar-rebuild", &nodes);
    assert_eq!(ids(&mut reader, "parse"), ["n1", "n2"]);
    assert_eq!(ids(&mut reader, "parse query"), ["n2"]);
    assert_eq!(ids(&mut reader, "view"), ["n3"]);
    assert_eq!(
        reader.expand_prefix("parse").unwrap(),
        ["parse", "parsequery"]
    );
}

#[test]
fn a_sync_is_seen_at_the_next_generation_check_and_tombstones_drop_old_hits() {
    let nodes = [func("n1", "alpha", "a.rs"), func("n2", "alpha", "b.rs")];
    let (_dir, mut writer, mut reader) = sidecar_with("sidecar-sync", &nodes);
    assert_eq!(ids(&mut reader, "alpha"), ["n1", "n2"]);
    writer.begin().unwrap();
    writer
        .replace_file(
            "a.rs",
            &[func("n1", "omega", "a.rs"), func("n3", "alphabet", "a.rs")],
        )
        .unwrap();
    writer.remove_file("b.rs").unwrap();
    writer.commit().unwrap();
    let found = reader.phrase_matches(&["alpha".to_string()], true).unwrap();
    assert_eq!(
        found,
        PhraseMatches {
            ids: vec!["n3".into()],
            base: 0,
            delta: 1
        }
    );
    assert_eq!(ids(&mut reader, "omega"), ["n1"]);
}

#[test]
fn a_missing_sidecar_is_no_sidecar() {
    let dir = TempDir::new("sidecar-missing");
    let db = dir.join(::store::location::DATABASE_FILENAME);
    assert!(SearchReader::open(&search_index_file_path(&db)).unwrap().is_none());
    assert!(!search_index_file_path(&db).exists());
}

#[test]
fn a_reader_answers_while_a_write_batch_holds_the_delta_lock_and_never_blocks_it() {
    let (_dir, mut writer, mut reader) =
        sidecar_with("sidecar-wal", &[func("n1", "before", "a.rs")]);
    writer.begin().unwrap();
    writer
        .replace_file("a.rs", &[func("n1", "after", "a.rs")])
        .unwrap();
    assert_eq!(ids(&mut reader, "before"), ["n1"]);
    assert!(ids(&mut reader, "after").is_empty());
    writer.commit().unwrap();
    assert_eq!(ids(&mut reader, "after"), ["n1"]);
}

#[test]
fn rit_a_rebuild_replaces_the_base_a_reader_has_open() {
    let dir_nodes = [func("n1", "first", "a.rs")];
    let (dir, mut writer, mut reader) = sidecar_with("sidecar-replace", &dir_nodes);
    assert_eq!(ids(&mut reader, "first"), ["n1"]);
    writer.rebuild(&[func("n2", "second", "b.rs")]).unwrap();
    let sidecar = search_index_file_path(&dir.join(::store::location::DATABASE_FILENAME));
    let stem = sidecar.file_stem().unwrap().to_str().unwrap();
    assert!(!sidecar.with_file_name(format!("{stem}-base-1.db")).exists());
    assert!(ids(&mut reader, "first").is_empty());
    assert_eq!(ids(&mut reader, "second"), ["n2"]);
}

#[test]
fn a_term_in_every_node_is_found_in_both_tiers() {
    // The Kit's impact for this term rounds to 0; exhaustive_scan still finds its postings.
    let nodes: Vec<Node> = (0..300)
        .map(|i| func(&format!("n{i}"), "common", "a.rs"))
        .collect();
    let (_dir, mut writer, mut reader) = sidecar_with("sidecar-common", &nodes);
    assert_eq!(ids(&mut reader, "common").len(), 300);
    let synced: Vec<Node> = (0..300)
        .map(|i| func(&format!("m{i}"), "common", "b.rs"))
        .collect();
    writer.begin().unwrap();
    writer.replace_file("b.rs", &synced).unwrap();
    writer.commit().unwrap();
    let found = reader
        .phrase_matches(&["common".to_string()], false)
        .unwrap();
    assert_eq!((found.base, found.delta), (300, 300));
}

#[test]
fn rit_the_sink_calls_reach_the_sidecar() {
    let dir = TempDir::new("sidecar-sink");
    let db = dir.join(::store::location::DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    let sink: &mut dyn SearchSink = &mut writer;
    sink.rebuild(&[func("n1", "x", "a.rs")]).unwrap();
    sink.begin().unwrap();
    sink.replace_file("b.rs", &[func("n2", "y", "b.rs")])
        .unwrap();
    sink.remove_file("a.rs").unwrap();
    sink.commit().unwrap();
    let mut reader = SearchReader::open(&search_index_file_path(&db)).unwrap().unwrap();
    assert!(ids(&mut reader, "x").is_empty());
    assert_eq!(ids(&mut reader, "y"), ["n2"]);
    sink.discard(&search_index_file_path(&db)).unwrap();
    assert!(SearchReader::open(&search_index_file_path(&db)).unwrap().is_none());
}

#[test]
#[ignore = "measurement: run in release with --ignored --nocapture"]
fn measure_rebuild_and_replace_at_twenty_thousand_nodes() {
    let nodes: Vec<Node> = (0..20_000)
        .map(|i| {
            let mut n = func(
                &format!("function:{i:032x}"),
                &format!("handle{}Event{}", i % 97, i),
                &format!("src/m{}/f{}.rs", i % 13, i / 100),
            );
            if i % 3 == 0 {
                n.docstring = Some(format!(
                    "Handles event {i} for the module and returns its result"
                ));
            }
            n
        })
        .collect();
    let dir = TempDir::new("sidecar-measure");
    let db = dir.join(::store::location::DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    let time = |what: &str, started: Instant| {
        println!("{what}: {:.1} ms", started.elapsed().as_secs_f64() * 1e3)
    };
    let started = Instant::now();
    writer.rebuild(&nodes).unwrap();
    time("rebuild 20000", started);
    let started = Instant::now();
    let mut reader = SearchReader::open(&search_index_file_path(&db)).unwrap().unwrap();
    time("reader open (loads base)", started);
    let started = Instant::now();
    assert_eq!(ids(&mut reader, "handles").len(), 6_667);
    time("query `handles` (6667 hits)", started);
    let file: Vec<Node> = nodes[..100]
        .iter()
        .map(|n| Node {
            name: format!("{}X", n.name),
            ..n.clone()
        })
        .collect();
    let started = Instant::now();
    writer.begin().unwrap();
    writer.replace_file("src/m0/f0.rs", &file).unwrap();
    writer.commit().unwrap();
    time("replace_file 100 nodes (begin..commit)", started);
    let started = Instant::now();
    assert_eq!(ids(&mut reader, "handles").len(), 6_667);
    time("query after the sync (reloads delta)", started);
}
