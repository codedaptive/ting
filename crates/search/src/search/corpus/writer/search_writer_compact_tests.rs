// codechi:test rit
//! `SearchWriter::compact`: the delta folded into a new base.

use super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use crate::search::corpus::corpus_test_support::docs_of;
use crate::search::corpus::corpus_test_support::kit_hits;
use crate::search::corpus::corpus_test_support::meta_of;
use crate::search::corpus::corpus_test_support::node;

#[test]
fn rit_the_synced_nodes_move_into_a_new_base_and_the_delta_empties() {
    let dir = TempDir::new("writer-compact");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    writer.rebuild(&[node("n1", "old", "a.ts")]).unwrap();
    writer.begin().unwrap();
    writer
        .replace_file("b.ts", &[node("n2", "synced", "b.ts")])
        .unwrap();
    writer.commit().unwrap();
    let all = [node("n1", "old", "a.ts"), node("n2", "synced", "b.ts")];
    writer.compact(&all).unwrap();
    let sidecar = writer.sidecar.clone();
    let meta = meta_of(&sidecar).unwrap();
    assert_eq!((meta.documents, meta.base_generation), (2, 2));
    assert!(docs_of(&sidecar).iter().all(|doc| doc.3 == 0));
    assert_eq!(
        kit_hits(&dir.join("ccting-search-base-2.db"), "synced"),
        ["n2"]
    );
    assert!(kit_hits(&dir.join("ccting-search-delta.db"), "synced").is_empty());
}

#[test]
fn compacting_inside_an_open_batch_is_refused_and_keeps_the_batch() {
    let dir = TempDir::new("writer-compact-batch");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    writer.rebuild(&[node("n1", "old", "a.ts")]).unwrap();
    writer.begin().unwrap();
    writer
        .replace_file("b.ts", &[node("n2", "pending", "b.ts")])
        .unwrap();
    assert!(writer.compact(&[]).is_err());
    writer.commit().unwrap();
    assert_eq!(meta_of(&writer.sidecar).unwrap().documents, 2);
}
