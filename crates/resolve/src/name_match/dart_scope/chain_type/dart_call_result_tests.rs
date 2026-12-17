// codechi:test rit
use super::dart_call_result;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    // Fork name-matcher.ts:5835-5839: calling an object uses its call method's return type.
    #[test]
    fn zit_call_result_uses_call_method_return_type() {
        let mut call = node("call", NodeKind::Method, "call", "Factory::call", "a.dart", Language::Dart, 2);
        call.return_type = Some("Product".into());
        let mut ctx = context_of(vec![node("factory", NodeKind::Class, "Factory", "Factory", "a.dart", Language::Dart, 1), call]);
        ctx.add_file("a.dart", "class Factory {\n Product call() => Product();\n}\n");
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 3);
        let value = super::dart_call_result("Factory", &[], &r, &ctx, &ExactNameMemo::default()).unwrap();
        assert_eq!(value.type_name, "Product");
        assert!(!value.is_static);
    }
}
