// codechi:test rit
use super::is_dart_setter;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;

    #[test]
    fn zit_setter_is_distinct_from_getter() {
        let mut ctx = context_of(vec![]);
        ctx.add_file("a.dart", "set value(int v) {}\nint get value => 1;\n");
        let setter = node("s", NodeKind::Method, "value", "A::value", "a.dart", Language::Dart, 1);
        let getter = node("g", NodeKind::Method, "value", "A::value", "a.dart", Language::Dart, 2);
        let memo = ExactNameMemo::default();
        assert!(super::is_dart_setter(&setter, &ctx, &memo));
        assert!(!super::is_dart_setter(&getter, &ctx, &memo));
    }
}
