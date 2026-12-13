pub(crate) fn explore_blast_file_list(files: &[&String], cap: usize) -> String {
    files.iter().take(cap).map(|f| format!("`{f}`")).collect::<Vec<_>>().join(", ")
}
