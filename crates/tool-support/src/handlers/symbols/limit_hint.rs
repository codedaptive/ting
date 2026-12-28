pub(crate) fn limit_hint(total: usize) -> String {
    if total <= 100 {
        return format!("pass limit: {total} to show all.");
    }
    format!("pass limit: 100 for the most (the CLI --limit {total} shows all).")
}
