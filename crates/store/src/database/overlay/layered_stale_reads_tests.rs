// codechi:test rit
mod integration {
    use super::super::overlay_fixture_tests::fixture;
    use crate::database::test_store::file;
    use crate::{CatalogReads, CountReads, EdgeReads, FileReads, NameSubstringOptions, NodeReads, ReferenceReads, StatsReads, Store, StoreBatch, StoreError};
    use shared::NodeKind;

    macro_rules! stale_read {
        ($name:ident, $call:expr) => {
            #[test]
            fn $name() {
                let f = fixture(stringify!($name));
                let writer = Store::open_writer(f.layer.base.layer_id().path()).unwrap();
                writer.write_batch(&StoreBatch { files: &[file("changed.ts", "changed")], ..Default::default() }).unwrap();
                assert!(matches!(($call)(&f.layer), Err(StoreError::StaleLayer { .. })));
            }
        };
    }

    stale_read!(zit_stale_node_by_id, |s: &crate::LayeredStore| s.node_by_id("b1"));
    stale_read!(zit_stale_nodes_by_ids, |s: &crate::LayeredStore| s.nodes_by_ids(&["b1"]));
    stale_read!(zit_stale_nodes_by_file, |s: &crate::LayeredStore| s.nodes_by_file("b.ts"));
    stale_read!(zit_stale_nodes_by_name, |s: &crate::LayeredStore| s.nodes_by_name("match-c"));
    stale_read!(zit_stale_nodes_by_qualified_name, |s: &crate::LayeredStore| s.nodes_by_qualified_name("b.ts::match-c"));
    stale_read!(zit_stale_nodes_by_lower_name, |s: &crate::LayeredStore| s.nodes_by_lower_name("match-c"));
    stale_read!(zit_stale_nodes_by_kind, |s: &crate::LayeredStore| s.nodes_by_kind(NodeKind::Function));
    stale_read!(zit_stale_nodes_by_prefix, |s: &crate::LayeredStore| s.nodes_by_name_prefix("match", 1));
    stale_read!(zit_stale_nodes_by_substring, |s: &crate::LayeredStore| s.nodes_by_name_substring("match", &NameSubstringOptions::default()));
    stale_read!(zit_stale_edges_out, |s: &crate::LayeredStore| s.edges_out("b1", &[]));
    stale_read!(zit_stale_edges_in, |s: &crate::LayeredStore| s.edges_in("b1", &[]));
    stale_read!(zit_stale_edges_out_of, |s: &crate::LayeredStore| s.edges_out_of(&["b1"], &[]));
    stale_read!(zit_stale_edges_into, |s: &crate::LayeredStore| s.edges_into(&["b1"], &[]));
    stale_read!(zit_stale_edges_of_kind, |s: &crate::LayeredStore| s.edges_of_kind(&[]));
    stale_read!(zit_stale_all_files, |s: &crate::LayeredStore| s.all_files());
    stale_read!(zit_stale_file_by_path, |s: &crate::LayeredStore| s.file_by_path("b.ts"));
    stale_read!(zit_stale_file_hashes, |s: &crate::LayeredStore| s.file_hashes());
    stale_read!(zit_stale_cobol_files, |s: &crate::LayeredStore| s.cobol_files_by_stem("member"));
    stale_read!(zit_stale_dominant_file, |s: &crate::LayeredStore| s.dominant_file());
    stale_read!(zit_stale_references_from, |s: &crate::LayeredStore| s.references_from("b1", &[]));
    stale_read!(zit_stale_pending_references, |s: &crate::LayeredStore| s.pending_references_after(0, 1, None));
    stale_read!(zit_stale_own_metadata, |s: &crate::LayeredStore| s.own_metadata("k"));
    stale_read!(zit_stale_counts, |s: &crate::LayeredStore| s.counts());
    stale_read!(zit_stale_node_kind_counts, |s: &crate::LayeredStore| s.node_kind_counts());
    stale_read!(zit_stale_edge_kind_counts, |s: &crate::LayeredStore| s.edge_kind_counts());
    stale_read!(zit_stale_file_language_counts, |s: &crate::LayeredStore| s.file_language_counts());
    stale_read!(zit_stale_catalog, |s: &crate::LayeredStore| s.node_catalog_after(0, 1));
    stale_read!(zit_stale_search_totals, |s: &crate::LayeredStore| s.search_totals(&[]));
    stale_read!(zit_stale_term_counts, |s: &crate::LayeredStore| s.term_document_counts(&["match"], &[]));
    stale_read!(zit_stale_prefix_counts, |s: &crate::LayeredStore| s.prefix_document_counts(&["mat"], &[]));
}
