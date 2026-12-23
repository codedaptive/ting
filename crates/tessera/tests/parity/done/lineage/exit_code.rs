pub(crate) fn exit_code(raw: &str) -> Option<&str> {
    raw.lines().next_back()?.strip_prefix("--- exit ")?.strip_suffix(" ---")
}
