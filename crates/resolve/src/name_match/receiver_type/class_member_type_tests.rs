// codechi:test rit
//! The type a class declares a member with.

use super::class_member_type::class_member_type;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use crate::test_support::node_at;
use crate::test_support::swift_project;
use ::shared::Language;
use ::shared::NodeKind;

const SWIFT: &str = "class Tests {
    var cache: ImageCache!
    let store = Store()
    func run(loader: Loader) {
        let local: Local = Local()
    }
}
";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_swift_property_annotated_with_its_type() {
    let ctx = swift_project(&[("Sources/A/T.swift", SWIFT)]);
    let cls = node_at(&ctx, "Sources/A/T.swift", 1);
    assert_eq!(
        class_member_type(&cls, "cache", &ctx).as_deref(),
        Some("ImageCache")
    );
    assert_eq!(class_member_type(&cls, "store", &ctx), None);
    assert_eq!(class_member_type(&cls, "local", &ctx), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_methods_parameter_is_no_member_but_a_headers_is() {
    let ctx = swift_project(&[("Sources/A/T.swift", SWIFT)]);
    let cls = node_at(&ctx, "Sources/A/T.swift", 1);
    assert_eq!(class_member_type(&cls, "loader", &ctx), None);
    let mut kt = MemoryContext::default();
    kt.add_file(
        "a/K.kt",
        "class Svc(private val sink: BufferedSink) {\n    fun f(other: Other) {}\n}\n",
    );
    let mut k = node(
        "k",
        NodeKind::Class,
        "Svc",
        "Svc",
        "a/K.kt",
        Language::Kotlin,
        1,
    );
    k.end_line = 3;
    assert_eq!(
        class_member_type(&k, "sink", &kt).as_deref(),
        Some("BufferedSink")
    );
}

#[test]
fn regex_once_class_member_boundaries_literal_unicode_and_lines() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a/K.kt", "class K {\n val myfoo: Wrong\n val foo2: Wrong\n val aXb: Wrong; val a.b: Dot\n val xcafé: Wrong\n val cafée: Wrong\n val café: Accent\n val split:\n Split\n}\n");
    let mut k = node("k", NodeKind::Class, "K", "K", "a/K.kt", Language::Kotlin, 1);
    k.end_line = 10;
    assert_eq!(class_member_type(&k, "foo", &ctx), None);
    assert_eq!(class_member_type(&k, "a.b", &ctx).as_deref(), Some("Dot"));
    assert_eq!(class_member_type(&k, "café", &ctx).as_deref(), Some("Accent"));
    assert_eq!(class_member_type(&k, "split", &ctx), None);

    ctx.add_file("a/J.java", "class J {\n Type myfoo;\n Type foo2;\n Wrong aXb; Dot a.b;\n Accent café;\n Split\n split;\n}\n");
    let mut j = node("j", NodeKind::Class, "J", "J", "a/J.java", Language::Java, 1);
    j.end_line = 8;
    assert_eq!(class_member_type(&j, "foo", &ctx), None);
    assert_eq!(class_member_type(&j, "a.b", &ctx).as_deref(), Some("Dot"));
    assert_eq!(class_member_type(&j, "café", &ctx).as_deref(), Some("Accent"));
    assert_eq!(class_member_type(&j, "split", &ctx), None);
}

#[test]
fn a_java_field_and_a_word_that_is_no_type() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "a/W.java",
        "class W {\n    private final JsonWriter<String> inner;\n    return value;\n    int count = 0;\n}\n",
    );
    let mut w = node(
        "w",
        NodeKind::Class,
        "W",
        "W",
        "a/W.java",
        Language::Java,
        1,
    );
    w.end_line = 5;
    assert_eq!(
        class_member_type(&w, "inner", &ctx).as_deref(),
        Some("JsonWriter")
    );
    assert_eq!(class_member_type(&w, "value", &ctx), None);
    assert_eq!(class_member_type(&w, "count", &ctx).as_deref(), Some("int"));
}

/// The declaration is read from the first member line that holds the name and declares it; a class whose lines never
/// hold the name declares nothing.
#[test]
fn zit_class_member_type_reads_the_line_that_declares_the_name() {
    for (file, language, source, name, expected) in [
        ("a/K.kt", Language::Kotlin, "class K {\n val foos: List\n val foo: Foo\n}\n", "foo", Some("Foo")),
        ("a/K.kt", Language::Kotlin, "class K {\n val foos: List\n val foo: Foo\n}\n", "bar", None),
        ("a/J.java", Language::Java, "class J {\n Type foo2;\n Bar foo;\n}\n", "foo", Some("Bar")),
        ("a/J.java", Language::Java, "class J {\n Type foo2;\n Bar foo;\n}\n", "baz", None),
    ] {
        let mut ctx = MemoryContext::default();
        ctx.add_file(file, source);
        let mut cls = node("c", NodeKind::Class, "C", "C", file, language, 1);
        cls.end_line = 4;
        assert_eq!(class_member_type(&cls, name, &ctx).as_deref(), expected, "{file} {name}");
    }
}

/// Outside a run nothing is remembered, so a changed file answers its new member type.
#[test]
fn a_changed_file_answers_its_new_member_type() {
    let mut ctx = MemoryContext::default();
    let mut k = node("k", NodeKind::Class, "K", "K", "a/K.kt", Language::Kotlin, 1);
    k.end_line = 3;
    for (row, (source, expected)) in [
        ("class K {\n val foo: Foo\n}\n", "Foo"),
        ("class K {\n val foo: Bar\n}\n", "Bar"),
    ]
    .into_iter()
    .enumerate()
    {
        ctx.add_file("a/K.kt", source);
        assert_eq!(class_member_type(&k, "foo", &ctx).as_deref(), Some(expected), "row {row}");
    }
}

mod integration {
    use super::*;
    use crate::driver::{next_run_id, RunScope};
    use ::resolve_base::store_context::StoreContext;
    use ::resolve_base::test_support::TempStore;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_class_member_type_memo_is_scoped_to_a_run() {
        let t = TempStore::new("member-type-run");
        t.write("a/K.kt", "class K {\n val foo: Foo\n}\n");
        let ctx = StoreContext::new(&t.store, t.root());
        let mut cls = node("k", NodeKind::Class, "K", "K", "a/K.kt", Language::Kotlin, 1);
        cls.end_line = 3;
        let ask = |calls| {
            assert_eq!(class_member_type(&cls, "foo", &ctx).as_deref(), Some("Foo"));
            assert_eq!(ctx.profile().methods["read_lines"].calls, calls);
        };
        {
            let _run = RunScope::enter(next_run_id());
            for calls in [2, 3] {
                ask(calls);
            }
        }
        {
            let _run = RunScope::enter(next_run_id());
            ask(5);
        }
        for calls in [7, 9] {
            ask(calls);
        }
    }
}
