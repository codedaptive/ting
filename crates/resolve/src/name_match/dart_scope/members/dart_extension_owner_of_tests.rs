// codechi:test rit
use super::dart_extension_owner_of;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;

    #[test]
    fn zit_generic_extension_owner_is_universal() {
        let owner = node("x", NodeKind::Class, "Everything", "Everything", "a.dart", Language::Dart, 1);
        let member = node("m", NodeKind::Method, "run", "Everything::run", "a.dart", Language::Dart, 2);
        let mut ctx = context_of(vec![owner, member.clone()]);
        ctx.add_file("a.dart", "extension Everything<T> on T {\n  void run() {}\n}\n");
        let found = super::dart_extension_owner_of(&member, &ctx, &ExactNameMemo::default()).unwrap();
        assert_eq!(found.on, vec!["T"]);
        assert!(found.named);
        assert!(found.universal);
    }

    #[test]
    fn zit_class_member_has_no_extension_owner() {
        let owner = node("x", NodeKind::Class, "Box", "Box", "a.dart", Language::Dart, 1);
        let member = node("m", NodeKind::Method, "run", "Box::run", "a.dart", Language::Dart, 2);
        let mut ctx = context_of(vec![owner, member.clone()]);
        ctx.add_file("a.dart", "class Box {\n  void run() {}\n}\n");
        assert!(super::dart_extension_owner_of(&member, &ctx, &ExactNameMemo::default()).is_none());
    }
}
