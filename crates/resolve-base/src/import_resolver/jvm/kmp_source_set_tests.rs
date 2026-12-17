// codechi:test zut
//! Source-set extraction.

use super::kmp_source_set::kmp_source_set;

#[test]
fn extracts_android_source_set() {
    // Fork import-resolver.ts:2750-2753.
    assert_eq!(kmp_source_set("lib/src/androidMain/kotlin/a/Util.kt").as_deref(), Some("androidMain"));
}

#[test]
fn no_source_set_outside_src() {
    // Fork import-resolver.ts:2750-2753.
    assert_eq!(kmp_source_set("lib/kotlin/a/Util.kt"), None);
}
