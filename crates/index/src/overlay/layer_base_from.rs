pub(super) fn layer_base_from(
    recorded_base: Option<String>,
    recorded_head: Option<String>,
) -> Option<String> {
    recorded_base.or(recorded_head)
}
