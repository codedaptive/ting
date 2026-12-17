// codechi:test zut
use crate::discover::build_output_folder_under_src;

#[test]
fn names_the_first_build_folder_below_src_for_build_output() {
    assert_eq!(build_output_folder_under_src("src/build/bundle.js").as_deref(), Some("src/build/"));
    assert_eq!(build_output_folder_under_src("src/build/types/index.d.ts").as_deref(), Some("src/build/"));
    assert_eq!(build_output_folder_under_src("a/src/x/Build/main.py").as_deref(), Some("a/src/x/Build/"));
    assert_eq!(
        build_output_folder_under_src("src/main/resources/build/Generated.java").as_deref(),
        Some("src/main/resources/build/")
    );
}

#[test]
fn leaves_hand_written_source_directories_jvm_packages_and_other_builds_alone() {
    for rel in [
        "src/build/page.tsx",
        "src/build/mod.rs",
        "src/build/legacy",
        "src/main/java/com/acme/build/Script.js",
        "build/bundle.js",
        "tools/build/release.js",
        "src/builder/a.js",
    ] {
        assert_eq!(build_output_folder_under_src(rel), None, "{rel}");
    }
}
