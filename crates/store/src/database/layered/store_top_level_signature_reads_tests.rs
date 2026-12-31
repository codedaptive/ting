// codechi:test rit
//! `TopLevelSignatureReads for Store`: the fork's "a sync links what a fresh index does" cases
//! (`__tests__/const-alias-flow.test.ts`), each as the index stands after its sync, asked what the sync asks.

mod integration {
    use ::shared::{Language, Node, NodeKind};
    use crate::database::test_store::{node, writer};
    use crate::{StoreBatch, TopLevelSignatureReads};

    /// A node of `kind` named `name` with qualified name `qualified` in `file`, its signature `signature`.
    fn ts(kind: NodeKind, name: &str, qualified: &str, file: &str, signature: &str) -> Node {
        Node {
            kind,
            qualified_name: qualified.into(),
            signature: Some(signature.into()),
            ..node(&format!("{file}:{qualified}"), name, file, 1)
        }
    }

    #[test]
    fn zit_top_level_signatures_mentioning_answers_the_fork_sync_cases() {
        use NodeKind::{Constant, Function, Import, Method, Variable};
        let fns_import = ts(Import, "fns", "fns", "use.ts", "import * as fns from './fns'");
        let after_target_added = vec![
            ts(Function, "other", "other", "fns.ts", "()"),
            ts(Function, "join", "join", "fns.ts", "()"),
            fns_import.clone(),
            ts(Constant, "late", "late", "use.ts", "= fns.join"),
        ];
        let after_alias_added = vec![
            ts(Constant, "a", "a", "a.ts", "= { f() {} }"),
            ts(Method, "f", "a::f", "a.ts", "()"),
            ts(Constant, "b", "b", "b.ts", "= a.f"),
        ];
        let after_target_removed = vec![
            ts(Function, "other", "other", "fns.ts", "()"),
            fns_import,
            ts(Constant, "alias", "alias", "use.ts", "= fns.join"),
        ];
        let cases: [(&str, Vec<Node>, &[&str], &[&str]); 4] = [
            ("case 1: an alias a sync adds", after_alias_added, &["b"], &[]),
            ("case 2: a target a sync adds", after_target_added.clone(), &["other", "join"], &["= fns.join"]),
            ("case 4: a target in a file a sync adds", after_target_added, &["join"], &["= fns.join"]),
            ("case 5: a sync removes the target", after_target_removed, &["other"], &[]),
        ];
        let kinds = [Constant, Variable];
        let languages = [Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx];
        for (case, nodes, names, expected) in cases {
            let (_dir, store) = writer("top-level-signatures-fork");
            store.write_batch(&StoreBatch { nodes: &nodes, ..StoreBatch::default() }).expect("write");
            let signatures = store.top_level_signatures_mentioning(&kinds, &languages, names).expect("read");
            assert_eq!(signatures, expected, "{case}");
        }
    }
}
