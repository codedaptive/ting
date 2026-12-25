pub(super) fn stopped_open_message(root: &str) -> String {
    format!("open of {root} stopped, at its deadline or by a cancel; the next open continues the layer")
}
