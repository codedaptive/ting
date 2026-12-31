// codechi:test rit
use super::type_dart_member_use;
use super::super::chain_text::DartChainLink;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    // Fork name-matcher.ts:5830-5831: a method tear-off is not its return value.
    #[test]
    fn zit_member_uncalled_method_is_tear_off() {
        let mut method = node("make", NodeKind::Method, "make", "Factory::make", "a.dart", Language::Dart, 2);
        method.return_type = Some("Product".into());
        let mut ctx = context_of(vec![method.clone()]);
        ctx.add_file("a.dart", "class Factory {\n Product make() => Product();\n}\n");
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 3);
        let link = DartChainLink { name: "make".into(), type_args: vec![], call: false, index: false };
        assert!(super::type_dart_member_use(&method, &link, &r, &ctx, &ExactNameMemo::default()).is_none());
    }

    // Fork name-matcher.ts:5829: calling a getter invokes the value returned by the getter.
    #[test]
    fn zit_member_called_getter_uses_held_call_method() {
        let mut getter = node("factory", NodeKind::Method, "factory", "Owner::factory", "a.dart", Language::Dart, 2);
        getter.return_type = Some("Factory".into());
        let mut call = node("call", NodeKind::Method, "call", "Factory::call", "a.dart", Language::Dart, 5);
        call.return_type = Some("Product".into());
        let mut ctx = context_of(vec![getter.clone(), node("factory-class", NodeKind::Class, "Factory", "Factory", "a.dart", Language::Dart, 4), call]);
        ctx.add_file("a.dart", "class Owner {\n Factory get factory => Factory();\n}\nclass Factory {\n Product call() => Product();\n}\n");
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 3);
        let link = DartChainLink { name: "factory".into(), type_args: vec![], call: true, index: false };
        let value = super::type_dart_member_use(&getter, &link, &r, &ctx, &ExactNameMemo::default()).unwrap();
        assert_eq!(value.type_name, "Product");
    }
}
