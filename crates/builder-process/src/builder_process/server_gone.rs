pub(super) fn server_gone(parent_at_start: u32, parent_now: u32) -> bool {
    parent_now != parent_at_start
}
