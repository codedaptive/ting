// codechi:test rit
use super::dart_variable_type;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    // Fork name-matcher.ts:5963-5964: an untyped local ends the search before a same-named constant.
    #[test]
    fn zit_variable_untyped_local_shadows_top_level_constant() {
        let constant = node("x", NodeKind::Constant, "x", "x", "a.dart", Language::Dart, 1);
        let mut ctx = context_of(vec![constant]);
        ctx.add_file("a.dart", "final Foo x = Foo();\nvoid f() { values.map((x) {\n  x.run();\n}); }\n");
        let mut r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 3);
        r.column = 7;
        assert_eq!(super::dart_variable_type("x", &r, &ctx, &ExactNameMemo::default(), 0), None);
    }
}
