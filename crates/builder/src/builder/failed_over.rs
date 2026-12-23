pub(super) fn failed_over(failed: Option<&str>, chain: Option<&str>) -> bool {
    failed.is_some() && failed == chain
}
