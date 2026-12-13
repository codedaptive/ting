//! Adds MCP-only sandbox responses while keeping cleanup's stand-ins as delegates.
use std::fs;
use std::path::Path;

pub fn install_mcp_fakes(root: &Path) {
    for (path, wrapper) in [
        (
            root.join("crates/tessera-parity/tests/parity/tool/tool.sh"),
            include_str!("fixtures/tool.sh"),
        ),
        (
            root.join("zone-stand-in.sh"),
            include_str!("fixtures/zone_stand_in.sh"),
        ),
    ] {
        fs::rename(&path, path.with_extension("sh.cleanup")).unwrap();
        fs::write(path, wrapper).unwrap();
    }
}
