// codechi:test rit
use super::super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::DATABASE_FILENAME;
use crate::search::corpus::base_path::base_path;
use crate::search::corpus::build_base::BASE_SHARD_DOCS;
use crate::search::corpus::corpus_test_support::{kit_document_count, kit_hits, meta_of, node};
use crate::SearchSink;

#[test]
fn zit_rebuild_with_progress_pulses_during_base_build_and_keeps_every_document() {
    let dir = TempDir::new("writer-rebuild-progress");
    let mut writer = SearchWriter::open(&dir.join(DATABASE_FILENAME)).unwrap();
    let base = base_path(&writer.sidecar, 1);
    let shard = base.with_extension("db.shard");
    let building = base.with_extension("db.tmp");
    let nodes: Vec<_> = (0..2 * BASE_SHARD_DOCS + 1)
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
    // Every node posts the name `x`: a term found in all 5,001 shows every shard's postings were merged.
    assert_eq!(kit_hits(&base, "x").len(), 5_001);
    assert_eq!(meta_of(&writer.sidecar).unwrap().documents, 5_001);
}
