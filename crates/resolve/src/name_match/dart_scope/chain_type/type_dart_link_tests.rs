// codechi:test rit
use super::type_dart_link;
use super::super::chain_text::DartChainLink;
use super::DartValue;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    // Fork name-matcher.ts:5799: indexing is not typed.
    #[test]
    fn zit_link_index_is_unknown() {
        let ctx = context_of(vec![]);
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 1);
        let value = DartValue { type_name: "Foo".into(), is_static: false, via_super: false, owner: None };
        let link = DartChainLink { name: String::new(), type_args: vec![], call: false, index: true };
        assert!(super::type_dart_link(&value, &link, &r, &ctx, &ExactNameMemo::default(), 0).is_none());
    }

    // Fork name-matcher.ts:5807: an enum member may be read but not called.
    #[test]
    fn zit_link_called_static_enum_member_is_unknown() {
        let mut member = node("red", NodeKind::EnumMember, "red", "Color::red", "a.dart", Language::Dart, 2);
        member.is_static = Some(true);
        let mut ctx = context_of(vec![node("color", NodeKind::Enum, "Color", "Color", "a.dart", Language::Dart, 1), member]);
        ctx.add_file("a.dart", "enum Color {\n red\n}\n");
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 3);
        let value = DartValue { type_name: "Color".into(), is_static: true, via_super: false, owner: None };
        let link = DartChainLink { name: "red".into(), type_args: vec![], call: true, index: false };
        assert!(super::type_dart_link(&value, &link, &r, &ctx, &ExactNameMemo::default(), 0).is_none());
    }
}
