pub(crate) fn explore_blast_more(count: usize, cap: usize, suffix: &str) -> String {
    if count > cap {
        format!(" +{}{suffix}", count - cap)
    } else {
        String::new()
    }
}
