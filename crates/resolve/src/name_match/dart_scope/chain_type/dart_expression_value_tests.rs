// codechi:test rit
use super::dart_expression_value;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    // Fork name-matcher.ts:5732: await is not interpreted as the future's result.
    #[test]
    fn zit_expression_await_returns_none() {
        let text = "await Foo()";
        let ctx = context_of(vec![node("foo", NodeKind::Class, "Foo", "Foo", "a.dart", Language::Dart, 1)]);
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 1);
        assert!(super::dart_expression_value(text, text.len() - 1, &r, &ctx, &ExactNameMemo::default(), 0).is_none());
    }

    // Fork name-matcher.ts:5734: a bare type is not an expression value.
    #[test]
    fn zit_expression_static_type_returns_none() {
        let ctx = context_of(vec![node("foo", NodeKind::Class, "Foo", "Foo", "a.dart", Language::Dart, 1)]);
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 1);
        assert!(super::dart_expression_value("Foo", 2, &r, &ctx, &ExactNameMemo::default(), 0).is_none());
    }
}
