pub(crate) fn layer_base_moved(recorded: Option<&str>, chain: &str) -> bool {
    match recorded {
        Some(recorded) => recorded != chain,
        None => chain.contains('/'),
    }
}
