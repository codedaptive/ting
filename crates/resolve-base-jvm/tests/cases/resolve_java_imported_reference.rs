//! Dotted Java and Kotlin references through an imported type (fork `resolveJavaImportedReference`,
//! import-resolver.ts:4113-4172). The nested-type path is tested in `import_strategy_impl_tests.rs`.

use resolve_base_jvm::resolve_java_imported_reference;
use resolve_base_imports::extract_import_mappings;
use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::shared_model::{EdgeKind, Language, NodeKind};

#[test]
fn zut_resolve_java_imported_reference_table() {
    let ctx = context_of(vec![
        node("foo", NodeKind::Class, "Foo", "com.acme::Foo", "src/com/acme/Foo.java", Language::Java, 1),
        node("foo-bar", NodeKind::Method, "bar", "com.acme::Foo::bar", "src/com/acme/Foo.java", Language::Java, 2),
        node("color", NodeKind::Enum, "Color", "com.acme::Color", "src/com/acme/Color.java", Language::Java, 1),
        node("color-red", NodeKind::EnumMember, "RED", "com.acme::Color::RED", "src/com/acme/Color.java", Language::Java, 2),
        node("limits", NodeKind::Class, "Limits", "com.acme::Limits", "src/com/acme/Limits.java", Language::Java, 1),
        node("limits-max", NodeKind::Field, "MAX", "com.acme::Limits::MAX", "src/com/acme/Limits.java", Language::Java, 2),
        node("a-util", NodeKind::Class, "Util", "a::Util", "src/a/Util.kt", Language::Kotlin, 1),
        node("b-u", NodeKind::Class, "U", "b::U", "src/b/U.kt", Language::Kotlin, 1),
        node("b-u-run", NodeKind::Method, "run", "b::U::run", "src/b/U.kt", Language::Kotlin, 2),
        node("other-bar", NodeKind::Method, "bar", "other::Foo::bar", "src/other/Foo.java", Language::Java, 2),
    ]);
    let calls = EdgeKind::Calls.into();
    let references = EdgeKind::References.into();
    let cases = [
        ("method on the imported type", "import com.acme.Foo;\n", "Foo.bar", calls, Language::Java, Some("foo-bar")),
        ("enum constant", "import com.acme.Color;\n", "Color.RED", references, Language::Java, Some("color-red")),
        ("static field", "import com.acme.Limits;\n", "Limits.MAX", references, Language::Java, Some("limits-max")),
        ("first import lacks the member", "import a.Util as U\nimport b.U\n", "U.run", calls, Language::Kotlin, Some("b-u-run")),
        ("member the type lacks", "import com.acme.Foo;\n", "Foo.baz", calls, Language::Java, None),
        ("bare imported name", "import com.acme.Foo;\n", "Foo", references, Language::Java, None),
        ("receiver not imported", "import com.acme.Color;\n", "Foo.bar", calls, Language::Java, None),
    ];
    for (name, source, reference, kind, language, expected) in cases {
        let imports = extract_import_mappings("src/Use.java", source, language);
        let r = uref("caller", reference, kind, "src/Use.java", language, 3);
        let got = resolve_java_imported_reference(&r, &imports, &ctx).map(|found| {
            assert_eq!(found.confidence, 0.9, "{name}");
            assert_eq!(found.resolved_by, resolve_base_model::types::ResolvedBy::Import, "{name}");
            found.target_node_id
        });
        assert_eq!(got.as_deref(), expected, "{name}");
    }
}
