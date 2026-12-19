use super::hidden_region::HiddenRegion;

impl HiddenRegion {
    pub(super) fn columns(table: &str) -> &'static [&'static str] {
        match table {
            "files" | "path_tombstones" => &["path"],
            "nodes" => &["id", "file_path"],
            "edges" | "edge_overrides" => &["source", "target", "kind", "line", "col"],
            "reference_overrides" => &["from_node_id", "reference_name", "reference_kind", "line", "col"],
            _ => &[],
        }
    }
}
