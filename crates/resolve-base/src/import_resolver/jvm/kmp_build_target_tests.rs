// codechi:test zut
//! Kotlin Multiplatform build targets.

use super::kmp_build_target::kmp_build_target;

#[test]
fn strips_unit_test_suffix() {
    // Fork import-resolver.ts:2755-2758.
    assert_eq!(kmp_build_target("androidUnitTest"), "android");
}

#[test]
fn strips_common_test_suffix() {
    // Fork import-resolver.ts:2755-2758.
    assert_eq!(kmp_build_target("commonTest"), "common");
}

#[test]
fn preserves_architecture_when_stripping_main() {
    // Fork import-resolver.ts:2755-2758.
    assert_eq!(kmp_build_target("iosArm64Main"), "iosArm64");
}

#[test]
fn name_without_suffix_is_its_own_target() {
    // Fork import-resolver.ts:2757: the pattern matches neither `Main` nor `Test`, so nothing is stripped.
    assert_eq!(kmp_build_target("iosX64"), "iosX64");
}
