// codechi:test rit
use super::dart_initializer_type;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    // Fork name-matcher.ts:6087-6094: commas inside type arguments do not terminate an initializer.
    #[test]
    fn zit_initializer_skips_type_argument_commas() {
        let text = "Foo<A, B>(); next();";
        let ctx = context_of(vec![node("foo", NodeKind::Class, "Foo", "Foo", "a.dart", Language::Dart, 1)]);
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 1);
        assert_eq!(super::dart_initializer_type(text, 0, &r, &ctx, &ExactNameMemo::default(), 0).as_deref(), Some("Foo"));
    }
}
