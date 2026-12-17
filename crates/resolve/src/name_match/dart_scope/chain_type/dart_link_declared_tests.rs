// codechi:test rit
use super::dart_link_declared;
use super::super::chain_text::DartChainLink;
use super::DartValue;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    // Fork name-matcher.ts:5703-5707: an instance member declaration blocks the generic-lookup fallback.
    #[test]
    fn zit_link_declared_finds_instance_method() {
        let mut ctx = context_of(vec![
            node("foo", NodeKind::Class, "Foo", "Foo", "a.dart", Language::Dart, 1),
            node("read", NodeKind::Method, "read", "Foo::read", "a.dart", Language::Dart, 2),
        ]);
        ctx.add_file("a.dart", "class Foo {\n void read() {}\n}\n");
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 3);
        let value = DartValue { type_name: "Foo".into(), is_static: false, via_super: false, owner: None };
        let link = DartChainLink { name: "read".into(), type_args: vec!["Bar".into()], call: true, index: false };
        assert!(super::dart_link_declared(&value, &link, &r, &ctx, &ExactNameMemo::default()));
    }
}
