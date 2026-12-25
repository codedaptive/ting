pub(super) fn stopped_open_message(root: &str) -> String {
    format!("open of {root} stopped at its deadline; the next open resumes the layer")
}
