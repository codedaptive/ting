pub(in crate::database) fn is_file_stat_column(column: &str) -> bool {
    matches!(column, "size" | "modified_at" | "indexed_at")
}
