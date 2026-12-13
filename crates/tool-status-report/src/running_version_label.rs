//! `running_version_label`: the version text of the status `Running Ting` line.

/// `v{version} (extraction {extraction_version})`, as the fork's `formatRunningVersion`: one leading `v` on
/// `version` is dropped before the `v` prefix is added, so `0.1.0` and `v0.1.0` both read `v0.1.0`.
pub(super) fn running_version_label(version: &str, extraction_version: u32) -> String {
    let version = version.strip_prefix('v').unwrap_or(version);
    format!("v{version} (extraction {extraction_version})")
}
