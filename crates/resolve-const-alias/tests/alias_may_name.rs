use shared_model::fixtures::node;
use ::shared_model::{Language, Node, NodeKind};
use graph_api::{FileWrites, TopLevelSignatureReads};
use graph_data::{GraphError, StoreBatch};
use graph_memory::MemoryGraph;
use resolve_const_alias::alias_may_name;
use std::cell::RefCell;

#[derive(Default)]
struct ObservedReads {
    graph: MemoryGraph,
    fail: bool,
    calls: RefCell<Vec<(Vec<NodeKind>, Vec<Language>, Vec<String>)>>,
}

fn definition(name: &str, kind: NodeKind, language: Language) -> Node {
    node(name, kind, name, name, "a.ts", language, 1)
}

impl TopLevelSignatureReads for ObservedReads {
    fn top_level_signatures_mentioning(
        &self,
        kinds: &[NodeKind],
        languages: &[Language],
        names: &[&str],
    ) -> Result<Vec<String>, GraphError> {
        self.calls.borrow_mut().push((
            kinds.to_vec(),
            languages.to_vec(),
            names.iter().map(|name| (*name).to_owned()).collect(),
        ));
        if self.fail {
            Err(GraphError::ReadOnly)
        } else {
            self.graph.top_level_signatures_mentioning(kinds, languages, names)
        }
    }
}

#[test]
fn alias_gate() {
    let many = |count| {
        (0..count)
            .map(|i| definition(&format!("name{i}"), NodeKind::Function, Language::Typescript))
            .collect::<Vec<_>>()
    };
    let mut sixty_four_with_duplicate = many(64);
    sixty_four_with_duplicate.push(sixty_four_with_duplicate[0].clone());
    let rows = [
        ("65 distinct names", many(65), "", true, false),
        ("64 distinct names", many(64), "", false, true),
        ("duplicate does not cross limit", sixty_four_with_duplicate, "", false, true),
        ("signature hit", vec![definition("join", NodeKind::Function, Language::Typescript)], "= fns.join", true, true),
        // Today's producers always write the "= " prefix on a value; this input pins the contract that only a
        // "= …" signature counts (alias_may_name.rs:21-22).
        ("only a \"= …\" signature counts", vec![definition("join", NodeKind::Function, Language::Typescript)], "fns.join", false, true),
        ("substring only", vec![definition("join", NodeKind::Function, Language::Typescript)], "= fns.joiner", false, true),
        ("python", vec![definition("join", NodeKind::Function, Language::Python)], "= fns.join", false, false),
        ("class", vec![definition("join", NodeKind::Class, Language::Typescript)], "= fns.join", false, false),
        ("method", vec![definition("join", NodeKind::Method, Language::Javascript)], "= fns.join", true, true),
        ("component", vec![definition("join", NodeKind::Component, Language::Tsx)], "= fns.join", true, true),
        ("constant", vec![definition("join", NodeKind::Constant, Language::Jsx)], "= fns.join", true, true),
        ("variable", vec![definition("join", NodeKind::Variable, Language::Typescript)], "= fns.join", true, true),
    ];
    for (label, defined, signature, expected, asked) in rows {
        let reads = ObservedReads::default();
        let mut alias = definition("alias", NodeKind::Constant, Language::Typescript);
        alias.signature = Some(signature.into());
        reads.graph.write_batch(&StoreBatch { nodes: &[alias], ..Default::default() }).unwrap();
        assert_eq!(alias_may_name(&reads, &defined).unwrap(), expected, "{label}");
        let calls = reads.calls.borrow();
        assert_eq!(calls.len(), usize::from(asked), "{label}");
        if asked {
            let (kinds, languages, names) = &calls[0];
            assert_eq!(kinds, &[NodeKind::Constant, NodeKind::Variable], "{label}");
            assert_eq!(languages, &[Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx], "{label}");
            let mut names = names.clone();
            names.sort();
            let mut expected_names: Vec<String> = defined.iter().map(|n| n.name.clone()).collect();
            expected_names.sort();
            expected_names.dedup();
            assert_eq!(names, expected_names, "{label}");
        }
    }
    let reads = ObservedReads { fail: true, ..Default::default() };
    let defined = [definition("join", NodeKind::Function, Language::Typescript)];
    assert!(matches!(alias_may_name(&reads, &defined), Err(GraphError::ReadOnly)), "store error");
    assert_eq!(reads.calls.borrow().len(), 1, "store error");
}

#[test]
fn aliases_link_functions_but_not_cycles_or_calls() {
    use resolve_const_alias::{const_alias_edges, has_const_alias_shape};
    use resolve_synthesis_graph::StoreSynthesisGraph;
    let mut nodes = vec![definition("run", NodeKind::Function, Language::Typescript)];
    for (name, signature) in [("alias", "= run"), ("left", "= right"), ("right", "= left")] {
        let mut n = definition(name, NodeKind::Constant, Language::Typescript);
        n.signature = Some(signature.into());
        nodes.push(n);
    }
    let db = MemoryGraph::default();
    db.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    let ctx = resolve_context_memory::context_of(nodes);
    let edges = const_alias_edges(&StoreSynthesisGraph::new(&db), &ctx);
    assert_eq!(edges.len(), 1);
    assert_eq!((edges[0].source.as_str(), edges[0].target.as_str()), ("alias", "run"));
    assert!(has_const_alias_shape("a.ts", "export const alias = run;"));
    assert!(!has_const_alias_shape("a.ts", "const alias = run();"));
    assert!(!has_const_alias_shape("a.py", "const alias = run;"));
}
