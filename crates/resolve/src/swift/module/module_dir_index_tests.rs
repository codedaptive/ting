// codechi:test zut
//! Where the module directory is.

use super::module_dir_index::module_dir_index;

#[test]
fn the_segment_after_the_last_sources_or_tests() {
    assert_eq!(module_dir_index(&["Sources", "Core"]), Some(1));
    assert_eq!(
        module_dir_index(&["Packages", "P", "Sources", "Core", "Sources", "Inner"]),
        Some(5)
    );
    assert_eq!(
        module_dir_index(&["Tests", "CoreTests", "Helpers"]),
        Some(1)
    );
}

#[test]
fn nothing_follows_or_nothing_named() {
    assert_eq!(module_dir_index(&["Sources"]), None);
    assert_eq!(module_dir_index(&["App", "Models"]), None);
    assert_eq!(module_dir_index(&[]), None);
    assert_eq!(module_dir_index(&["Sources", "Core", "Sources"]), None);
}
