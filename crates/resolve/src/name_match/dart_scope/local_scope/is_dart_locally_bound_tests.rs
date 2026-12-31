// codechi:test rit
use super::is_dart_locally_bound;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::context_of;

mod integration {
    use super::*;

    #[test]
    fn zit_local_is_bound_only_inside_its_block() {
        let text = "void f() { { var item = 1; item.run(); } item.run(); }\n";
        let mut ctx = context_of(vec![]);
        ctx.add_file("a.dart", text);
        let memo = ExactNameMemo::default();
        let inside = text.find("item.run").unwrap();
        let outside = text.rfind("item.run").unwrap();
        assert!(super::is_dart_locally_bound("a.dart", "item", inside, &ctx, &memo));
        assert!(!super::is_dart_locally_bound("a.dart", "item", outside, &ctx, &memo));
    }
}
