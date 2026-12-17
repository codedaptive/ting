// codechi:test rit
use super::is_dart_name_hidden;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    #[test]
    fn zit_local_hides_name() {
        let text = "void f() { var p = 1; p.run(); }\n";
        let mut ctx = context_of(vec![]);
        ctx.add_file("a.dart", text);
        let r = uref("f", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 1);
        assert!(super::is_dart_name_hidden("p", &r, text.find("p.run").unwrap(), &ctx, &ExactNameMemo::default()));
    }

    #[test]
    fn zit_enclosing_type_member_hides_name() {
        let owner = node("a", NodeKind::Class, "A", "A", "a.dart", Language::Dart, 1);
        let field = node("p", NodeKind::Method, "p", "A::p", "a.dart", Language::Dart, 2);
        let mut ctx = context_of(vec![owner, field]);
        let text = "class A {\n int get p => 1;\n void f() { p.run(); }\n}\n";
        ctx.add_file("a.dart", text);
        let r = uref("f", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 3);
        assert!(super::is_dart_name_hidden("p", &r, text.find("p.run").unwrap(), &ctx, &ExactNameMemo::default()));
    }
}
