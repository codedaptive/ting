// codechi:test rit
use super::dart_lineage;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;

    #[test]
    fn zit_lineage_counts_shortest_distances() {
        let nodes = vec![
            node("a", NodeKind::Class, "A", "A", "a.dart", Language::Dart, 1),
            node("b", NodeKind::Class, "B", "B", "b.dart", Language::Dart, 1),
        ];
        let mut ctx = context_of(nodes);
        ctx.add_file("a.dart", "class A extends B implements C {}\n");
        ctx.add_file("b.dart", "class B extends C {}\n");
        let lineage = super::dart_lineage("A", &ctx, &ExactNameMemo::default());
        assert_eq!(lineage.get("A"), Some(&0));
        assert_eq!(lineage.get("B"), Some(&1));
        assert_eq!(lineage.get("C"), Some(&1));
    }

    #[test]
    fn zit_lineage_is_capped_at_forty_types() {
        let mut ctx = context_of(vec![]);
        for i in 0..42 {
            let name = format!("C{i}");
            let path = format!("{name}.dart");
            ctx.add_node(node(&name, NodeKind::Class, &name, &name, &path, Language::Dart, 1));
            ctx.add_file(&path, &format!("class {name} extends C{} {{}}\n", i + 1));
        }
        let lineage = super::dart_lineage("C0", &ctx, &ExactNameMemo::default());
        assert_eq!(lineage.len(), 40);
        assert_eq!(lineage.get("C39"), Some(&39));
        assert!(!lineage.contains_key("C40"));
    }
}
