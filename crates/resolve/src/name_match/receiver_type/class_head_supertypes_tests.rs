// codechi:test rit
//! The supertypes a class head names.

use super::class_head_supertypes::class_head_supertypes;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn heads(text: &str, language: Language) -> Vec<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a/A.x", text);
    let cls = node("c", NodeKind::Class, "A", "A", "a/A.x", language, 1);
    class_head_supertypes(&cls, &ctx)
}

#[test]
fn a_swift_or_kotlin_colon_clause() {
    assert_eq!(
        heads("class Leaf: Base, Marker {\n}\n", Language::Swift),
        ["Base", "Marker"]
    );
    assert_eq!(
        heads("class Cache: ImageCache {", Language::Swift),
        ["ImageCache"]
    );
    assert_eq!(
        heads(
            "class Repo(val db: Db) : Base<Item>(db), Store {",
            Language::Kotlin
        ),
        ["Base", "Store"]
    );
}

#[test]
fn a_java_extends_and_implements_clause_over_lines() {
    assert_eq!(
        heads(
            "public class A extends B<T>\n    implements C, D // note: E\n{",
            Language::Java
        ),
        ["B", "C", "D"]
    );
}

#[test]
fn a_csharp_where_clause_ends_the_list_and_lowercase_words_drop() {
    assert_eq!(
        heads(
            "class A : Base<T>, IThing where T : Other {",
            Language::Csharp
        ),
        ["Base", "IThing"]
    );
    assert_eq!(
        heads("class A : object, fooBar {", Language::Csharp),
        ["Bar"]
    );
}

#[test]
fn a_head_with_no_supertypes() {
    assert!(heads("class A {\n    val b: B\n}\n", Language::Kotlin).is_empty());
}
