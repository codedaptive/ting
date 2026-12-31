// codechi:test rit
use super::dart_extension_decl;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;

    #[test]
    fn zit_extension_declaration_past_annotation() {
        let mut ctx = context_of(vec![]);
        ctx.add_file("a.dart", "@internal\nextension Read on Box {}\n");
        let n = node("x", NodeKind::Class, "Read", "Read", "a.dart", Language::Dart, 1);
        assert_eq!(super::dart_extension_decl(&n, &ctx, &ExactNameMemo::default()), Some(true));
    }

    #[test]
    fn zit_extension_type_is_not_extension() {
        let mut ctx = context_of(vec![]);
        ctx.add_file("a.dart", "extension type Id(int value) {}\n");
        let n = node("x", NodeKind::Class, "Id", "Id", "a.dart", Language::Dart, 1);
        assert_eq!(super::dart_extension_decl(&n, &ctx, &ExactNameMemo::default()), None);
    }

    #[test]
    fn zit_generic_unnamed_extension() {
        let mut ctx = context_of(vec![]);
        ctx.add_file("a.dart", "extension<T extends Object> on List<T> {}\n");
        let n = node("x", NodeKind::Class, "anonymous", "anonymous", "a.dart", Language::Dart, 1);
        assert_eq!(super::dart_extension_decl(&n, &ctx, &ExactNameMemo::default()), Some(false));
    }
}
