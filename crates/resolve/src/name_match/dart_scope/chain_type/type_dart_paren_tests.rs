// codechi:test rit
use super::super::chain_text::DartChainHead;
use super::type_dart_paren;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    // Fork name-matcher.ts:5719-5723: a cast determines the parenthesized value's type.
    #[test]
    fn zit_paren_cast_uses_cast_type() {
        let text = "(x as Foo)";
        let mut ctx = context_of(vec![]);
        ctx.add_file("a.dart", text);
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 1);
        let head = DartChainHead::Paren { open: 0, close: text.len() - 1 };
        let value = type_dart_paren(&head, &r, &ctx, &ExactNameMemo::default(), 0).unwrap();
        assert_eq!(value.type_name, "Foo");
        assert!(!value.is_static);
    }

    // Fork name-matcher.ts:5724-5726: otherwise type the final operand.
    #[test]
    fn zit_paren_null_coalesce_uses_last_operand() {
        let text = "(a ?? Todo())";
        let mut ctx = context_of(vec![node("todo", NodeKind::Class, "Todo", "Todo", "a.dart", Language::Dart, 1)]);
        ctx.add_file("a.dart", text);
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 1);
        let head = DartChainHead::Paren { open: 0, close: text.len() - 1 };
        let value = type_dart_paren(&head, &r, &ctx, &ExactNameMemo::default(), 0).unwrap();
        assert_eq!(value.type_name, "Todo");
        assert!(!value.is_static);
    }
}
