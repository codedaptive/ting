//! `written_path`: a written dotted name as a `::` path.

/// `API.PackageController.Model` as `API::PackageController::Model`, up to the last segment equal to `name`; `None`
/// when `name` is not a segment.
pub fn written_path(written: &str, name: &str) -> Option<String> {
    let segs: Vec<&str> = written.split('.').collect();
    let at = segs.iter().rposition(|s| *s == name)?;
    Some(segs[..=at].join("::"))
}
