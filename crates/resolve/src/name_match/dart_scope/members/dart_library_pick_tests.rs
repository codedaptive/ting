// codechi:test rit
use super::dart_library_pick;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn function(id: &str, file: &str) -> Node {
    node(id, NodeKind::Function, "run", "run", file, Language::Dart, 1)
}

mod integration {
    use super::*;

    #[test]
    fn zit_own_file_precedes_part_and_other_library() {
        let mut ctx = context_of(vec![]);
        ctx.add_file("lib/main.dart", "part 'part.dart';\n");
        ctx.add_file("lib/part.dart", "part of 'main.dart';\n");
        let r = uref("f", "run", EdgeKind::Calls.into(), "lib/main.dart", Language::Dart, 1);
        let nodes = vec![function("part", "lib/part.dart"), function("own", "lib/main.dart"), function("other", "other.dart")];
        assert_eq!(super::dart_library_pick(&nodes, &r, &ctx, &ExactNameMemo::default()).map(|n| n.id), Some("own".into()));
    }

    #[test]
    fn zit_part_precedes_other_library() {
        let mut ctx = context_of(vec![]);
        ctx.add_file("lib/main.dart", "part 'part.dart';\n");
        ctx.add_file("lib/part.dart", "part of 'main.dart';\n");
        let r = uref("f", "run", EdgeKind::Calls.into(), "lib/main.dart", Language::Dart, 1);
        let nodes = vec![function("other", "other.dart"), function("part", "lib/part.dart")];
        assert_eq!(super::dart_library_pick(&nodes, &r, &ctx, &ExactNameMemo::default()).map(|n| n.id), Some("part".into()));
    }

    #[test]
    fn zit_unique_declaration_is_picked_outside_library() {
        let ctx = context_of(vec![]);
        let r = uref("f", "run", EdgeKind::Calls.into(), "main.dart", Language::Dart, 1);
        let nodes = vec![function("only", "other.dart")];
        assert_eq!(super::dart_library_pick(&nodes, &r, &ctx, &ExactNameMemo::default()).map(|n| n.id), Some("only".into()));
    }
}
