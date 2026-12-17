// codechi:test zit
//! `index_dir_name_for`: the fork's wsl-shared-index "data directory on a Windows drive" cases, with WSL
//! decided by the test.

use super::index_dir_name_for::index_dir_name_for;
use crate::test_dir::TestDir;

#[test]
fn gives_a_fresh_project_on_a_wsl_drive_its_own_ccting_wsl() {
    let root = TestDir::new("dirname-fresh");
    assert_eq!(
        index_dir_name_for(root.path(), None, || true),
        ".ccting-wsl"
    );
}

#[test]
fn keeps_an_index_already_built_in_ccting() {
    let root = TestDir::new("dirname-kept");
    std::fs::create_dir(root.join(".ccting")).expect("mkdir");
    std::fs::write(root.join(".ccting/ccting.db"), b"").expect("write");
    assert_eq!(
        index_dir_name_for(root.path(), None, || true),
        ".ccting"
    );
}

#[test]
fn stays_on_ccting_wsl_after_windows_builds_a_ccting_beside_it() {
    let root = TestDir::new("dirname-stays");
    std::fs::create_dir(root.join(".ccting-wsl")).expect("mkdir");
    std::fs::create_dir(root.join(".ccting")).expect("mkdir");
    std::fs::write(root.join(".ccting/ccting.db"), b"").expect("write");
    assert_eq!(
        index_dir_name_for(root.path(), None, || true),
        ".ccting-wsl"
    );
}

#[test]
fn does_not_count_a_ccting_with_no_database_as_an_index() {
    let root = TestDir::new("dirname-nodb");
    std::fs::create_dir(root.join(".ccting")).expect("mkdir");
    assert_eq!(
        index_dir_name_for(root.path(), None, || true),
        ".ccting-wsl"
    );
}

#[test]
fn lets_ccting_dir_decide_without_asking_about_wsl() {
    let root = TestDir::new("dirname-env");
    let asked = |name| index_dir_name_for(root.path(), Some(name), || panic!("WSL was asked"));
    assert_eq!(asked(".ccting-custom"), ".ccting-custom");
    assert_eq!(asked(".ccting"), ".ccting");
}

#[test]
fn keeps_ccting_off_a_windows_drive() {
    let root = TestDir::new("dirname-off");
    assert_eq!(
        index_dir_name_for(root.path(), None, || false),
        ".ccting"
    );
}
