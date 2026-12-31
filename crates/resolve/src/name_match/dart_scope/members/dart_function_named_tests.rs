// codechi:test rit
use super::dart_function_named;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    #[test]
    fn zit_enclosing_type_member_precedes_top_level_function() {
        let owner = node("a", NodeKind::Class, "A", "A", "a.dart", Language::Dart, 1);
        let member = node("m", NodeKind::Method, "run", "A::run", "a.dart", Language::Dart, 2);
        let top = node("f", NodeKind::Function, "run", "run", "a.dart", Language::Dart, 7);
        let mut ctx = context_of(vec![owner, member, top]);
        ctx.add_file("a.dart", "class A {\n void run() {}\n void call() { run(); }\n}\n\n\nvoid run() {}\n");
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 3);
        assert_eq!(super::dart_function_named("run", &r, &ctx, &ExactNameMemo::default()).map(|n| n.id), Some("m".into()));
    }
}
