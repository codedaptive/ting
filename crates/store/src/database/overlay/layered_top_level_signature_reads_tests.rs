// codechi:test rit
//! `TopLevelSignatureReads for LayeredStore`: the base's rows of a file the overlay rewrites are hidden, the rest of
//! both layers answer, in kind, file, line, id order.

mod integration {
    use ::shared::{Language, Node, NodeKind};
    use crate::database::test_store::{file, node, writer};
    use crate::{LayeredStore, StoreBatch, TopLevelSignatureReads};

    /// A top-level node `id` of `kind` in `file` at `line`, its signature `signature`.
    fn top(id: &str, kind: NodeKind, file: &str, line: u32, signature: &str) -> Node {
        Node { kind, qualified_name: id.into(), signature: Some(signature.into()), ..node(id, id, file, line) }
    }

    #[test]
    fn zit_top_level_signatures_mentioning_over_a_stack() {
        let (dir, base) = writer("top-level-signatures-layered");
        base.write_batch(&StoreBatch {
            nodes: &[
                top("x-old", NodeKind::Constant, "a.ts", 1, "= old.join"),
                top("v", NodeKind::Variable, "b.ts", 1, "= v.join"),
                top("y", NodeKind::Constant, "b.ts", 2, "= b.join"),
            ],
            files: &[file("a.ts", "old"), file("b.ts", "base")],
            ..StoreBatch::default()
        }).expect("base");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).expect("create");
        layer.overlay.write_batch(&StoreBatch {
            nodes: &[top("x", NodeKind::Constant, "a.ts", 3, "= new.join"), top("z", NodeKind::Constant, "c.ts", 1, "= c.join")],
            files: &[file("a.ts", "new"), file("c.ts", "overlay")],
            ..StoreBatch::default()
        }).expect("overlay");
        let signatures = layer
            .top_level_signatures_mentioning(&[NodeKind::Variable, NodeKind::Constant], &[Language::Typescript], &["join"])
            .expect("read");
        assert_eq!(signatures, ["= new.join", "= b.join", "= c.join", "= v.join"]);
        assert!(layer.top_level_signatures_mentioning(&[NodeKind::Constant], &[Language::Typescript], &[]).expect("read").is_empty());
    }
}
