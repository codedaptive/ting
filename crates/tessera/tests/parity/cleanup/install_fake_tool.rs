use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

pub fn install_fake_tool(root: &Path) {
    fs::create_dir_all(root.join("crates/tessera/tests/parity/tool")).unwrap();
    fs::write(
        root.join("crates/tessera/tests/parity/tool/tool.sh"),
        include_str!("fixtures/fake_tool.sh"),
    )
    .unwrap();
    fs::write(
        root.join("zone-stand-in.sh"),
        include_str!("fixtures/zone_stand_in.sh"),
    )
    .unwrap();
    let make = root.join("tool-bin/make");
    fs::create_dir_all(root.join("tool-bin")).unwrap();
    fs::write(&make, include_str!("fixtures/fake_make.sh")).unwrap();
    fs::set_permissions(&make, fs::Permissions::from_mode(0o755)).unwrap();
}
