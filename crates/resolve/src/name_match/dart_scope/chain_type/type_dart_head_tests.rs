// codechi:test rit
use super::type_dart_head;
use super::super::chain_text::DartChainHead;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

fn head(name: &str, keyword: &str) -> DartChainHead {
    DartChainHead::Name { name: name.into(), type_args: vec![], call: false, keyword: keyword.into(), at: 0 }
}

mod integration {
    use super::*;

    // Fork name-matcher.ts:5750: an is-test does not produce an instance.
    #[test]
    fn zit_head_is_test_returns_none() {
        let ctx = context_of(vec![]);
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 2);
        assert!(super::type_dart_head(&head("Foo", "is"), &r, &ctx, &ExactNameMemo::default(), 0).is_none());
    }

    // Fork name-matcher.ts:5745-5748: super retains the enclosing type and marks inherited lookup.
    #[test]
    fn zit_head_super_marks_inherited_lookup() {
        let ctx = context_of(vec![node("foo", NodeKind::Class, "Foo", "Foo", "a.dart", Language::Dart, 1)]);
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 2);
        let value = super::type_dart_head(&head("super", ""), &r, &ctx, &ExactNameMemo::default(), 0).unwrap();
        assert_eq!(value.type_name, "Foo");
        assert!(value.via_super);
        assert!(!value.is_static);
    }

    // Fork name-matcher.ts:5745-5748: this uses the enclosing type without inherited-only lookup.
    #[test]
    fn zit_head_this_is_enclosing_instance() {
        let ctx = context_of(vec![node("foo", NodeKind::Class, "Foo", "Foo", "a.dart", Language::Dart, 1)]);
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 2);
        let value = super::type_dart_head(&head("this", ""), &r, &ctx, &ExactNameMemo::default(), 0).unwrap();
        assert_eq!(value.type_name, "Foo");
        assert!(!value.via_super);
        assert!(!value.is_static);
    }
}
