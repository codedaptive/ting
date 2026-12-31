// codechi:test rit
use ::shared::GitignoreRules;
use crate::discover::JVM_BUILD_PACKAGE_DIRS;

#[test]
fn match_build_folders_under_a_jvm_source_root_only() {
    let rules = GitignoreRules::from_lines(&JVM_BUILD_PACKAGE_DIRS);
    assert!(rules.ignores("src/main/java/com/acme/build/"));
    assert!(rules.ignores("module/src/test/kotlin/build/"));
    assert!(!rules.ignores("src/main/resources/build/"));
    assert!(!rules.ignores("src/build/"));
}
