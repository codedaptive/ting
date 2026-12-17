// codechi:test rit
use super::dart_constant_type;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    #[test]
    fn zit_regex_once_u2_constant_names_and_partial_utf8_window() {
        let first = node("first", NodeKind::Constant, "first", "first", "a.dart", Language::Dart, 1);
        let dollar = node("dollar", NodeKind::Constant, "$value", "$value", "a.dart", Language::Dart, 1);
        let mut ctx = context_of(vec![first.clone(), dollar.clone()]);
        let prefix = "const Wrong firstExtra = 0; const First first = 1; const Second $value = 2;";
        let source = format!("{}{}é", prefix, " ".repeat(599 - prefix.len()));
        ctx.add_file("a.dart", &source);
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 1);
        let memo = ExactNameMemo::default();
        assert_eq!(dart_constant_type(&first, &r, &ctx, &memo, 0).as_deref(), Some("First"));
        assert_eq!(dart_constant_type(&dollar, &r, &ctx, &memo, 0).as_deref(), Some("Second"));
    }

    // Fork name-matcher.ts:6119: a static constant's declared type is its held type.
    #[test]
    fn zit_constant_declared_held_type() {
        let constant = node("posix", NodeKind::Constant, "posix", "Style::posix", "a.dart", Language::Dart, 2);
        let mut ctx = context_of(vec![constant.clone()]);
        ctx.add_file("a.dart", "class Style {\n static final Style posix = PosixStyle();\n}\n");
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 1);
        assert_eq!(super::dart_constant_type(&constant, &r, &ctx, &ExactNameMemo::default(), 0).as_deref(), Some("Style"));
    }
}
