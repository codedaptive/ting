//! The search sidecar over real files in a temp folder, through the public surface: a rebuild then queries, a sync
//! seen after the reader's generation check, tombstones, a missing sidecar, a reader beside an open write batch, a
//! rebuild replacing a base a reader has open, a term in every node, and the `SearchSink` calls. The 20,000-node
//! measurement is available in release builds with the `measurements` feature.

use search_corpus_api::CorpusRead;
use ::shared::test_support::TempDir;
use ::search_sink_api::SearchSink;
use ::shared_model::Node;
use ::shared_model::NodeKind as K;
use ::search_sidecar::search_sidecar_path;
use ::search_corpus_api::PhraseMatches;
use ::search_reader::SearchReader;
use ::search_writer::SearchWriter;
use ::search_corpus_api::Fts5CorpusStats;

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
    let db = dir.join(::store_location::DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.rebuild(nodes).unwrap();
    let reader = SearchReader::open(&db).unwrap().expect("a rebuilt sidecar");
    (dir, writer, reader)
}

mod reader;
use reader::*;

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

fn rit_a_rebuild_replaces_the_base_a_reader_has_open() {
    let dir_nodes = [func("n1", "first", "a.rs")];
    let (dir, mut writer, mut reader) = sidecar_with("sidecar-replace", &dir_nodes);
    assert_eq!(ids(&mut reader, "first"), ["n1"]);
    writer.rebuild(&[func("n2", "second", "b.rs")]).unwrap();
    let sidecar = search_sidecar_path(&dir.join(::store_location::DATABASE_FILENAME));
    let stem = sidecar.file_stem().unwrap().to_str().unwrap();
    assert!(!sidecar.with_file_name(format!("{stem}-base-1.db")).exists());
    assert!(ids(&mut reader, "first").is_empty());
    assert_eq!(ids(&mut reader, "second"), ["n2"]);
}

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

fn rit_the_sink_calls_reach_the_sidecar() {
    let dir = TempDir::new("sidecar-sink");
    let db = dir.join(::store_location::DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&db).unwrap();
    let sink: &mut dyn SearchSink = &mut writer;
    sink.rebuild(&[func("n1", "x", "a.rs")]).unwrap();
    sink.begin().unwrap();
    sink.replace_file("b.rs", &[func("n2", "y", "b.rs")])
        .unwrap();
    sink.remove_file("a.rs").unwrap();
    sink.commit().unwrap();
    let mut reader = SearchReader::open(&db).unwrap().unwrap();
    assert!(ids(&mut reader, "x").is_empty());
    assert_eq!(ids(&mut reader, "y"), ["n2"]);
    sink.discard(&db).unwrap();
    assert!(SearchReader::open(&db).unwrap().is_none());
}

#[cfg(feature = "measurements")]
mod timing;

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_a_rebuild_answers_phrases_prefixes_and_totals,
        a_sync_is_seen_at_the_next_generation_check_and_tombstones_drop_old_hits,
        a_missing_sidecar_is_no_sidecar,
        rit_a_rebuild_replaces_the_base_a_reader_has_open,
        a_term_in_every_node_is_found_in_both_tiers,
        rit_the_sink_calls_reach_the_sidecar,
    );
}
