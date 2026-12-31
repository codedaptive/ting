// codechi:test rit
use super::is_dart_getter;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;

    #[test]
    fn zit_getter_return_type_wraps_onto_next_line() {
        let mut ctx = context_of(vec![]);
        ctx.add_file("a.dart", "String\n  get title => '';\n");
        let getter = node("g", NodeKind::Method, "title", "A::title", "a.dart", Language::Dart, 1);
        assert!(super::is_dart_getter(&getter, &ctx, &ExactNameMemo::default()));
    }

    #[test]
    fn zit_regular_method_is_not_getter() {
        let mut ctx = context_of(vec![]);
        ctx.add_file("a.dart", "String title() => '';\n");
        let method = node("m", NodeKind::Method, "title", "A::title", "a.dart", Language::Dart, 1);
        assert!(!super::is_dart_getter(&method, &ctx, &ExactNameMemo::default()));
    }
}
