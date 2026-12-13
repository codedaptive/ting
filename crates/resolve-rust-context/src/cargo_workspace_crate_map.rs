//! `cargo_workspace_crate_map`: a workspace's crate names and the member directories they are in.

use std::sync::Arc;

use ::resolve_base::cargo_manifest::read_cargo_crate_map;
use crate::rust_cx::RustCx;

/// The one workspace crate map for scope and framework resolution, matching the fork's `getCargoWorkspaceCrateMap`
/// (cargo-workspace.ts at 4fdda779): `read_cargo_crate_map`, memoized so it is read once per memo.
pub fn cargo_workspace_crate_map(cx: RustCx) -> Arc<Vec<(String, String)>> {
    if let Some(hit) = cx.memo.crate_map.get("") {
        return hit;
    }
    cx.memo.crate_map.put(String::new(), Arc::new(read_cargo_crate_map(cx.ctx)))
}
