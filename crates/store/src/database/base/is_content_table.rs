pub(in crate::database) fn is_content_table(table: &str) -> bool {
    matches!(
        table,
        "nodes"
            | "edges"
            | "unresolved_refs"
            | "files"
            | "name_segment_vocab"
            | "search_lengths"
            | "search_terms"
            | "path_tombstones"
            | "edge_overrides"
            | "reference_overrides"
            | "layer_held_paths"
            | "layer_node_pairs"
            | "edge_override_causes"
            | "reference_override_causes"
    )
}
