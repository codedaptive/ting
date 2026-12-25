pub(super) fn catch_up_layers_owed(stopped: bool, ok: bool) -> bool {
    ok && !stopped
}
