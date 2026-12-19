pub(super) fn failed_over(failed: Option<u64>, pin: Option<u64>) -> bool {
    failed.is_some() && failed == pin
}
