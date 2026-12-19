pub(crate) fn base_chain(revision: u64, below: Option<&str>) -> String {
    match below {
        None => revision.to_string(),
        Some(below) => format!("{revision}/{below}"),
    }
}
