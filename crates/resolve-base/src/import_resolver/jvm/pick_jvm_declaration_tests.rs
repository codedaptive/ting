// codechi:test rit
//! Platform selection among expect/actual declarations.

use super::pick_jvm_declaration::pick_jvm_declaration;
use super::test_fixture::{declaration, reference};
use ::shared::{Language, Node};

fn declarations() -> Vec<Node> {
    vec![
        declaration("ios", "lib/src/iosMain/kotlin/Foo.kt", Some("actual")),
        declaration("android", "lib/src/androidMain/kotlin/Foo.kt", Some("actual")),
        declaration("jvm", "lib/src/jvmMain/kotlin/Foo.kt", Some("actual")),
        declaration("expect", "lib/src/commonMain/kotlin/Foo.kt", Some("expect")),
    ]
}

#[test]
fn no_actuals_uses_closest() {
    // Fork import-resolver.ts:2776-2778.
    let nodes = vec![declaration("far", "lib/a/Foo.kt", None), declaration("near", "lib/b/Foo.kt", None)];
    let r = reference("com.acme.Foo", "lib/b/Use.kt", Language::Kotlin);
    assert_eq!(pick_jvm_declaration(&nodes, &r).id, "near");
}

#[test]
fn common_main_importer_selects_expect() {
    // Fork import-resolver.ts:2779-2782.
    let r = reference("com.acme.Foo", "lib/src/commonMain/kotlin/Use.kt", Language::Kotlin);
    assert_eq!(pick_jvm_declaration(&declarations(), &r).id, "expect");
}

#[test]
fn android_main_importer_selects_own_actual() {
    // Fork import-resolver.ts:2783-2784.
    let r = reference("com.acme.Foo", "lib/src/androidMain/kotlin/Use.kt", Language::Kotlin);
    assert_eq!(pick_jvm_declaration(&declarations(), &r).id, "android");
}

#[test]
fn java_outside_source_sets_prefers_non_android_jvm_actual() {
    // Fork import-resolver.ts:2785-2789.
    let r = reference("com.acme.Foo", "sample/java/Use.java", Language::Java);
    assert_eq!(pick_jvm_declaration(&declarations(), &r).id, "jvm");
}

#[test]
fn java_android_path_prefers_android_actual() {
    // Fork import-resolver.ts:2785-2789.
    let r = reference("com.acme.Foo", "sample/android/java/Use.java", Language::Java);
    assert_eq!(pick_jvm_declaration(&declarations(), &r).id, "android");
}

#[test]
fn ios_architecture_inherits_ios_actual() {
    // Fork import-resolver.ts:2791-2792.
    let r = reference("com.acme.Foo", "lib/src/iosArm64Main/kotlin/Use.kt", Language::Kotlin);
    assert_eq!(pick_jvm_declaration(&declarations(), &r).id, "ios");
}

#[test]
fn kotlin_jvm_module_main_prefers_non_android_jvm_actual() {
    // Fork import-resolver.ts:2785-2789: a plain `src/main` module builds for the JVM, as Java does.
    let r = reference("com.acme.Foo", "app/src/main/kotlin/Use.kt", Language::Kotlin);
    assert_eq!(pick_jvm_declaration(&declarations(), &r).id, "jvm");
}
