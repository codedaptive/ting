// codechi:test rit
use super::dart_prefixed_decls;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    #[test]
    fn zit_prefix_finds_only_imported_top_level_declarations() {
        let yes = node("yes", NodeKind::Function, "run", "run", "lib/a.dart", Language::Dart, 1);
        let no = node("no", NodeKind::Function, "run", "run", "lib/b.dart", Language::Dart, 1);
        let mut ctx = context_of(vec![yes, no]);
        ctx.add_file("pubspec.yaml", "name: app\n");
        ctx.add_file("lib/main.dart", "import 'a.dart' as p;\n");
        ctx.add_file("lib/a.dart", "void run() {}\n");
        ctx.add_file("lib/b.dart", "void run() {}\n");
        let r = uref("f", "run", EdgeKind::Calls.into(), "lib/main.dart", Language::Dart, 1);
        let ids: Vec<_> = super::dart_prefixed_decls("p", "run", &r, &ctx, &ExactNameMemo::default()).into_iter().map(|n| n.id).collect();
        assert_eq!(ids, vec!["yes"]);
    }
}
