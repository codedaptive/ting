pub(crate) fn layer_scope_current(
    dirty_paths_recorded: bool,
    stored_digest: Option<&str>,
    current_digest: &dyn Fn() -> String,
) -> bool {
    dirty_paths_recorded
        && stored_digest.is_some_and(|digest| !digest.is_empty() && digest == current_digest())
}
