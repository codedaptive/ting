// codechi:test zut

use crate::database::base::is_content_table::is_content_table;

#[test]
fn index_and_overlay_tables_are_content() {
    for table in [
        "nodes",
        "edges",
        "unresolved_refs",
        "files",
        "name_segment_vocab",
        "search_lengths",
        "search_terms",
        "path_tombstones",
        "edge_overrides",
        "reference_overrides",
        "layer_held_paths",
        "layer_node_pairs",
        "edge_override_causes",
        "reference_override_causes",
    ] {
        assert!(is_content_table(table), "{table}");
    }
}

#[test]
fn metadata_and_other_tables_are_not_content() {
    for table in [
        "project_metadata",
        "nodes_fts",
        "schema_versions",
        "",
        "layers_below",
        "layer_search_totals",
    ] {
        assert!(!is_content_table(table), "{table}");
    }
}
