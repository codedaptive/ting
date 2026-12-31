// codechi:test zut
use super::temp_dir;

#[test]
fn an_owning_folder_is_accepted_by_generic_path_apis() {
    let dir = temp_dir("cleanup-as-ref");
    assert!(std::fs::metadata(&dir).unwrap().is_dir());
}
