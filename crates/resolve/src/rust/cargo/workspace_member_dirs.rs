use super::cargo_workspace_crate_map;
use crate::rust::RustCx;

pub(super) fn workspace_member_dirs(cx: RustCx) -> Vec<String> {
    cargo_workspace_crate_map(cx)
        .iter()
        .map(|(_, dir)| match dir.strip_prefix("./").unwrap_or(dir) {
            "." => String::new(),
            path => path.to_owned(),
        })
        .collect()
}
