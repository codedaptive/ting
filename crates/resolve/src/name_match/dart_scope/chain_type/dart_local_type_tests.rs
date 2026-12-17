// codechi:test rit
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

fn local(source: &str, name: &str) -> Option<Option<String>> {
    let mut ctx = context_of(vec![node("foo", NodeKind::Class, "Foo", "Foo", "a.dart", Language::Dart, 1)]);
    ctx.add_file("a.dart", source);
    let mut r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 2);
    r.column = 7;
    super::dart_local_type(name, &r, &ctx, &ExactNameMemo::default(), 0)
}

mod integration {
    use super::*;

    // Fork name-matcher.ts:6000-6003: a nullable prefixed parameter has the simple type name.
    #[test]
    fn zit_local_typed_parameter() {
        assert_eq!(local("void f(p.Foo? x) {\n  x.run();\n}\n", "x"), Some(Some("Foo".into())));
    }

    // Fork name-matcher.ts:6005-6008: infer a final variable from its initializer.
    #[test]
    fn zit_local_final_constructor_initializer() {
        assert_eq!(local("void f() { final x = Foo();\n  x.run();\n}\n", "x"), Some(Some("Foo".into())));
    }

    // Fork name-matcher.ts:6009-6018: an untyped closure parameter shadows other declarations.
    #[test]
    fn zit_local_untyped_closure_parameter() {
        assert_eq!(local("void f() { values.map((x) {\n  x.run();\n}); }\n", "x"), Some(None));
    }

    // Fork name-matcher.ts:6014-6015: a catch parameter is declared but untyped.
    #[test]
    fn zit_local_untyped_catch_parameter() {
        assert_eq!(local("void f() { try {} catch (x) {\n  x.run();\n} }\n", "x"), Some(None));
    }

    // Fork name-matcher.ts:6020: no declaration is distinct from an untyped declaration.
    #[test]
    fn zit_local_missing_declaration() {
        assert_eq!(local("void f() {\n  x.run();\n}\n", "x"), None);
    }
}
