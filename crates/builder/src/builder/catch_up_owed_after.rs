pub(super) fn catch_up_owed_after(failed: bool, stopped: bool, files_written: usize) -> bool {
    failed && (!stopped || files_written > 0)
}
