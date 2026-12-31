// codechi:test rit
use super::dart_return_type;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;

    #[test]
    fn zit_function_type_parameter_is_substituted() {
        let mut f = node("f", NodeKind::Function, "of", "of", "a.dart", Language::Dart, 1);
        f.return_type = Some("T".into());
        f.type_parameters = Some(vec!["T".into()]);
        let mut ctx = context_of(vec![f.clone()]);
        ctx.add_file("a.dart", "T of<T>() => throw 0;\n");
        assert_eq!(super::dart_return_type(&f, &["Widget".to_string()], &ctx, &ExactNameMemo::default()), Some("Widget".into()));
    }

    #[test]
    fn zit_class_type_parameter_has_no_concrete_return_type() {
        let mut owner = node("a", NodeKind::Class, "Box", "Box", "a.dart", Language::Dart, 1);
        owner.type_parameters = Some(vec!["T".into()]);
        let mut f = node("f", NodeKind::Method, "get", "Box::get", "a.dart", Language::Dart, 2);
        f.return_type = Some("T".into());
        f.end_line = 3;
        let mut ctx = context_of(vec![owner, f.clone()]);
        ctx.add_file("a.dart", "class Box<T> {\n T get() => throw 0;\n}\n");
        assert_eq!(super::dart_return_type(&f, &[], &ctx, &ExactNameMemo::default()), None);
    }
}
