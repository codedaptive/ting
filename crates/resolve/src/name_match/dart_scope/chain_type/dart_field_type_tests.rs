// codechi:test rit
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

fn field(source: &str, name: &str) -> Option<String> {
    let mut ctx = context_of(vec![
        node("box", NodeKind::Class, "Box", "Box", "a.dart", Language::Dart, 1),
        node("cache", NodeKind::Class, "Cache", "Cache", "a.dart", Language::Dart, 5),
    ]);
    ctx.add_file("a.dart", source);
    let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 3);
    super::dart_field_type("Box", name, &r, &ctx, &ExactNameMemo::default(), 0)
}

mod integration {
    use super::*;

    #[test]
    fn zit_regex_once_u2_getters_and_initializers_keep_names_distinct() {
        let getters = "abstract class Box {\n  Wrong get itemized; Cache get item; Other get $other;\n}\n";
        assert_eq!(field(getters, "item").as_deref(), Some("Cache"));
        assert_eq!(field(getters, "$other").as_deref(), Some("Other"));
        let initializers = "class Box {\n  final itemized = Nope(); final item = Cache();\n}\n\nclass Cache {}\n";
        assert_eq!(field(initializers, "item").as_deref(), Some("Cache"));
        assert_eq!(field(initializers, "missing"), None);
    }

    // Fork name-matcher.ts:6134-6135: a field without its own node is read from the class.
    #[test]
    fn zit_field_reads_declared_type_without_field_node() {
        assert_eq!(field("class Box {\n  final Cache item;\n}\n", "item").as_deref(), Some("Cache"));
    }

    // Fork name-matcher.ts:6136-6141: an abstract getter can also have no node.
    #[test]
    fn zit_field_reads_abstract_getter_without_node() {
        assert_eq!(field("abstract class Box {\n  Cache? get item;\n}\n", "item").as_deref(), Some("Cache"));
    }

    // Fork name-matcher.ts:6146-6150: an untyped field's initializer can determine its type.
    #[test]
    fn zit_field_reads_constructor_initializer() {
        assert_eq!(field("class Box {\n  final item = Cache();\n}\n\nclass Cache {}\n", "item").as_deref(), Some("Cache"));
    }
}
