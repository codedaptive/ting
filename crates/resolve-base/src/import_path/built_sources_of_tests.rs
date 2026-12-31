// codechi:test zut
//! `built_sources_of`: build output mapped back to the source folders it may come from.

use super::built_sources_of::built_sources_of;

#[test]
fn mirrors_the_build_folder_under_src_then_drops_a_format_subfolder() {
    assert_eq!(
        built_sources_of("dist/node/index.js", ""),
        ["src/node/index", "src/index"]
    );
    assert_eq!(
        built_sources_of("dist/utils/path.js", ""),
        ["src/utils/path"]
    );
    assert_eq!(
        built_sources_of("dist/esm/index.mjs", ""),
        ["src/esm/index", "src/index"]
    );
    assert_eq!(
        built_sources_of("dist/types/index.d.ts", ""),
        ["src/types/index", "src/index"]
    );
}

#[test]
fn works_below_the_packages_directory() {
    assert_eq!(
        built_sources_of("packages/utils/lib/path.js", "packages/utils"),
        ["packages/utils/src/path"]
    );
}

#[test]
fn a_target_outside_a_build_folder_or_the_package_has_no_source() {
    assert!(built_sources_of("src/index.ts", "").is_empty());
    assert!(built_sources_of("dist/index.js", "packages/utils").is_empty());
}

#[test]
fn a_stem_that_is_already_under_src_or_empty_is_dropped() {
    assert!(built_sources_of("dist/src/index.js", "")
        .iter()
        .all(|s| s != "src/src/index"));
    assert!(built_sources_of("dist/.js", "").is_empty());
}
