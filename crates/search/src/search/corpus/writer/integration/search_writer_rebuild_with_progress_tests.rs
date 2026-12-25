// codechi:test zit
use super::super::search_writer::SearchWriter;
use crate::search::corpus::corpus_test_support::{kit_document_count, kit_hits, meta_of, node};
use crate::SearchSink;
use ::shared::test_support::TempDir;
use ::store::location::{search_base_path, search_index_file_path, DATABASE_FILENAME};

#[test]
fn zit_rebuild_with_progress_pulses_during_base_build_and_keeps_every_document() {
    let dir = TempDir::new("writer-rebuild-progress");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    let base = search_base_path(&writer.sidecar, 1);
    let shard = base.with_extension("db.shard");
    let building = base.with_extension("db.tmp");
    let nodes: Vec<_> = (0..5_001)
        .map(|id| node(&format!("n{id}"), "x", "a.ts"))
        .collect();
    let mut pulses = Vec::new();
    let sink: &mut dyn SearchSink = &mut writer;

    sink.rebuild_with_progress(&nodes, &mut || {
        pulses.push(shard.exists() || building.exists());
    })
    .unwrap();

    assert!(pulses.iter().filter(|&&inside_build| inside_build).count() >= 3);
    assert_eq!(kit_document_count(&base), 5_001);
    assert_eq!(kit_hits(&base, "x").len(), 5_001);
    assert_eq!(meta_of(&writer.sidecar).unwrap().documents, 5_001);
}
