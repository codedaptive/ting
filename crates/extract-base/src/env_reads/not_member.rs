pub(crate) fn not_member(before: &str) -> bool {
    !before.trim_end().ends_with('.')
}
