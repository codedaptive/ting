// codechi:test zit
//! A real path is the canonical folder; a missing path has none.

use super::native_real_path::native_real_path;
use crate::test_support::TempDir;

#[cfg(unix)]
#[test]
fn an_existing_folder_resolves_and_a_missing_one_does_not() {
    let dir = TempDir::new("native-real-path");
    std::fs::create_dir(dir.join("sub")).unwrap();
    // TempDir's path is canonical, so `sub/..` under it really names that path.
    assert_eq!(native_real_path(&dir.join("sub/..")), Some(dir.path.clone()));
    assert_eq!(native_real_path(&dir.join("missing")), None);
}

#[cfg(windows)]
#[test]
fn a_folder_named_with_a_lone_surrogate_keeps_its_name() {
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    let dir = TempDir::new("native-real-path-wide");
    let name = [vec![u16::from(b'a'), 0xD800], "b".encode_utf16().collect()].concat();
    let sub = dir.path.join(OsString::from_wide(&name));
    std::fs::create_dir(&sub).unwrap();
    let real = native_real_path(&sub).expect("the folder resolves");
    let last: Vec<u16> = real.file_name().unwrap().encode_wide().collect();
    assert_eq!(last, name);
}
