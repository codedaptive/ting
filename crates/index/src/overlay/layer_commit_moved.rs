pub(crate) fn layer_commit_moved(recorded: Option<&str>, commit: &str) -> bool {
    recorded.is_some_and(|previous| previous != commit)
}
