//! Platform selection among expect/actual declarations.

use resolve_context_memory::context_of;
use resolve_base_model::types::UnresolvedRef;

fn target(nodes: Vec<Node>, r: &UnresolvedRef) -> String {
    resolve_base_jvm::resolve_jvm_import(r, &context_of(nodes)).unwrap().target_node_id
}
use crate::fixtures::{declaration, reference};
use ::shared_model::{Language, Node};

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
    assert_eq!(target(nodes, &r), "near");
}

#[test]
fn multiplatform_imports_follow_the_callers_source_set() {
    for (path, language, expected) in [
        ("lib/src/commonMain/kotlin/Use.kt", Language::Kotlin, "expect"),
        ("lib/src/androidMain/kotlin/Use.kt", Language::Kotlin, "android"),
        ("sample/java/Use.java", Language::Java, "jvm"),
        ("sample/android/java/Use.java", Language::Java, "android"),
        ("lib/src/iosArm64Main/kotlin/Use.kt", Language::Kotlin, "ios"),
        ("app/src/main/kotlin/Use.kt", Language::Kotlin, "jvm"),
    ] {
        let r = reference("com.acme.Foo", path, language);
        assert_eq!(target(declarations(), &r), expected, "{path}");
    }
}
