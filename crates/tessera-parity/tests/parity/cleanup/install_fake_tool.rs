//! Writes the fake tool adapter into the sandbox, the stand-in for the Rust steps and a fake ccjin in
//! `<root>/jin-bin` (base_env puts it first on PATH): the scripts call crates/tessera-parity/tests/parity/tool/tool.sh, and
//! start each Rust step with `ccjin run --live`, which the fake answers by running the stand-in.
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

pub fn install_fake_tool(root: &Path) {
    fs::create_dir_all(root.join("crates/tessera-parity/tests/parity/tool")).unwrap();
    fs::write(
        root.join("crates/tessera-parity/tests/parity/tool/tool.sh"),
        include_str!("fixtures/fake_tool.sh"),
    )
    .unwrap();
    fs::write(
        root.join("zone-stand-in.sh"),
        include_str!("fixtures/zone_stand_in.sh"),
    )
    .unwrap();
    let ccjin = root.join("jin-bin/ccjin");
    fs::create_dir_all(root.join("jin-bin")).unwrap();
    fs::write(&ccjin, include_str!("fixtures/fake_ccjin.sh")).unwrap();
    fs::set_permissions(&ccjin, fs::Permissions::from_mode(0o755)).unwrap();
}
