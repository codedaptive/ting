// codechi:test rit
//! `Store::references_from`: one node's references of the kinds asked, any status, by name then row id.

mod integration {
    use ::shared::EdgeKind;
    use ::shared::ReferenceKind;
    use crate::database::test_references::with_references;
    use crate::database::Store;

    /// `(reference_name, line)` of each reference `references_from` returns.
    fn names_and_lines(store: &Store, node: &str, kinds: &[ReferenceKind]) -> Vec<(String, u32)> {
        store
            .references_from(node, kinds)
            .expect("read")
            .into_iter()
            .map(|r| (r.reference_name, r.line))
            .collect()
    }

    fn owned(pairs: &[(&str, u32)]) -> Vec<(String, u32)> {
        pairs.iter().map(|&(n, l)| (n.to_string(), l)).collect()
    }

    #[test]
    fn zit_reads_one_kind_by_name_then_row_id_including_failed_rows() {
        let (_dir, store) = with_references("refs-from-calls");
        let calls = [ReferenceKind::Edge(EdgeKind::Calls)];
        // Line 3 is parked as failed and still read; `zeta` was written first and still sorts last.
        assert_eq!(
            names_and_lines(&store, "a1", &calls),
            owned(&[("alpha", 3), ("alpha", 8), ("zeta", 1)])
        );
    }

    #[test]
    fn zit_reads_several_kinds_in_binary_name_order() {
        let (_dir, store) = with_references("refs-from-kinds");
        let kinds = [
            ReferenceKind::Edge(EdgeKind::Calls),
            ReferenceKind::Edge(EdgeKind::Extends),
            ReferenceKind::Edge(EdgeKind::Implements),
        ];
        // Binary order puts the capital `Base` before `alpha`; the function_ref `fn` is not asked for.
        assert_eq!(
            names_and_lines(&store, "a1", &kinds),
            owned(&[
                ("Base", 2),
                ("alpha", 3),
                ("alpha", 5),
                ("alpha", 8),
                ("zeta", 1)
            ])
        );
    }

    #[test]
    fn zit_reads_function_refs_and_keeps_the_row_id() {
        let (_dir, store) = with_references("refs-from-fnref");
        let found = store
            .references_from("a1", &[ReferenceKind::FunctionRef])
            .expect("read");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].reference_name, "fn");
        assert!(found[0].row_id.is_some());
    }

    #[test]
    fn zit_no_kinds_or_an_unknown_node_read_nothing() {
        let (_dir, store) = with_references("refs-from-empty");
        assert!(names_and_lines(&store, "a1", &[]).is_empty());
        assert!(names_and_lines(&store, "zz", &[ReferenceKind::Edge(EdgeKind::Calls)]).is_empty());
    }
}
