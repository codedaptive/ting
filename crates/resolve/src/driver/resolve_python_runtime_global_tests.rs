use std::ops::ControlFlow;

use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind, ReferenceKind, UnresolvedReference};

use super::resolve_python_runtime_global::resolve_python_runtime_global;
use super::ReferenceResolver;

fn python(id: &str, kind: NodeKind, name: &str, file: &str, line: u32) -> Node {
    node(id, kind, name, name, file, Language::Python, line)
}

fn project(caller_source: &str, mut nodes: Vec<Node>) -> MemoryContext {
    nodes.push(python("caller", NodeKind::Function, "caller", "caller.py", 2));
    let mut ctx = context_of(nodes);
    ctx.add_disk_file("caller.py", caller_source);
    ctx
}

#[test]
fn zut_runtime_global_batch_route_links_every_file_named_module_function() {
    let ctx = project(
        "host: object\ndef caller():\n    host.die()\n",
        vec![
            python("b", NodeKind::Function, "die", "bin/b/die.py", 1),
            python("a", NodeKind::Function, "die", "bin/a/die.py", 1),
            python("elsewhere", NodeKind::Function, "die", "share/other.py", 1),
            python("suffix", NodeKind::Function, "die", "share/nodie.py", 1),
            python("outer", NodeKind::Function, "outer", "c/die.py", 1),
            python("nested", NodeKind::Function, "die", "c/die.py", 2),
            python("method", NodeKind::Method, "die", "d/die.py", 2),
        ],
    );
    let refs = [UnresolvedReference {
        from_node_id: "caller".into(),
        reference_name: "host.die".into(),
        reference_kind: EdgeKind::Calls.into(),
        line: 3,
        column: 4,
        file_path: Some("caller.py".into()),
        language: Some(Language::Python),
        ..Default::default()
    }];
    let resolver = ReferenceResolver::new(&ctx);
    let ControlFlow::Continue(result) =
        resolver.resolve_all_with_progress(&refs, &mut |_| ControlFlow::Continue(()))
    else {
        panic!("unexpected stop")
    };

    let edges: Vec<_> = resolver
        .create_edges(&result.resolved)
        .into_iter()
        .map(|e| {
            let metadata = serde_json::Value::from(e.metadata.unwrap_or_default());
            (e.target, metadata)
        })
        .collect();
    let metadata = serde_json::json!({"confidence": 0.7, "resolvedBy": "instance-method", "refName": "host.die"});
    assert_eq!(edges, [("a".to_string(), metadata.clone()), ("b".to_string(), metadata)]);
    assert_eq!((result.stats.total, result.stats.resolved, result.stats.unresolved), (1, 1, 0));
    assert!(result.resolved[0].by_name);
}

#[test]
fn zut_runtime_global_annotated_project_class_keeps_typed_target_despite_file_named_decoy() {
    let at = |id: &str, kind, name: &str, qualified: &str, file: &str, start, end| {
        let mut n = node(id, kind, name, qualified, file, Language::Python, start);
        n.end_line = end;
        n
    };
    for (annotation, expected) in [("Database", ("typed", 0.9)), ("object", ("decoy", 0.7))] {
        let mut ctx = context_of(vec![
            at("host", NodeKind::Variable, "host", "host", "caller.py", 1, 1),
            at("caller", NodeKind::Function, "caller", "caller", "caller.py", 2, 3),
            at("class", NodeKind::Class, "Database", "Database", "caller.py", 5, 7),
            at("typed", NodeKind::Method, "query", "Database::query", "caller.py", 6, 7),
            at("decoy", NodeKind::Function, "query", "query", "share/query.py", 1, 2),
        ]);
        ctx.add_disk_file(
            "caller.py",
            &format!("host: {annotation}\ndef caller():\n    host.query()\n\nclass Database:\n    def query(self):\n        pass\n"),
        );
        let refs = [UnresolvedReference {
            from_node_id: "caller".into(),
            reference_name: "host.query".into(),
            reference_kind: EdgeKind::Calls.into(),
            line: 3,
            column: 4,
            file_path: Some("caller.py".into()),
            language: Some(Language::Python),
            ..Default::default()
        }];
        let ControlFlow::Continue(result) =
            ReferenceResolver::new(&ctx).resolve_all_with_progress(&refs, &mut |_| ControlFlow::Continue(()))
        else {
            panic!("unexpected stop")
        };
        let found: Vec<_> = result.resolved.iter().map(|m| (m.target_node_id.as_str(), m.confidence)).collect();
        assert_eq!(found, [expected], "{annotation}");
    }
}

#[test]
fn zut_runtime_global_eligibility_by_reference_and_file_bindings() {
    let linked = || Some(Some(vec!["land".to_string()]));
    let parameter = |kind, signature: &str| {
        let mut n = python("taker", kind, "load", "caller.py", 4);
        n.signature = Some(signature.into());
        vec![n]
    };
    let named = |kind| vec![python("local", kind, "host", "caller.py", 4)];
    let sources = [
        ("host: object\n", vec![], linked()),
        ("def caller():\n    host.land()\n", vec![], linked()),
        ("def caller():\n    global host\n    host.land()\n", vec![], linked()),
        ("host: Optional[object]\nhost.ready = True\n", vec![], linked()),
        ("host: object\n", parameter(NodeKind::Function, "(hosts, other: str = 'x')"), linked()),
        ("import host\n", vec![], None),
        ("from pkg import host\n", vec![], None),
        ("from pkg import *\n", vec![], None),
        ("host = make()\n", vec![], None),
        ("host: object = None\n", vec![], None),
        ("def load():\n    global host\n    host = make()\n", vec![], None),
        ("for host in hosts:\n    pass\n", vec![], None),
        ("use = lambda host: host.land()\n", vec![], None),
        ("", named(NodeKind::Class), None),
        ("", named(NodeKind::Function), None),
        ("", parameter(NodeKind::Function, "(a,  # loader\n host=None)"), None),
        ("", parameter(NodeKind::Method, "(self, *host: str) -> None"), None),
    ];
    let land = || python("land", NodeKind::Function, "land", "share/land.py", 1);
    let answer = |ctx: &MemoryContext, name: &str, kind: ReferenceKind, language: Language| {
        let r = uref("caller", name, kind, "caller.py", language, 3);
        resolve_python_runtime_global(&r, ctx).map(|found| {
            found.map(|m| {
                let also = m.also_targets.into_iter().map(|t| t.target_node_id);
                std::iter::once(m.target_node_id).chain(also).collect::<Vec<_>>()
            })
        })
    };
    let calls = ReferenceKind::Edge(EdgeKind::Calls);
    for (source, mut nodes, expected) in sources {
        nodes.push(land());
        let ctx = project(source, nodes);
        assert_eq!(answer(&ctx, "host.land", calls, Language::Python), expected, "{source:?}");
    }

    let ctx = project("host: object\n", vec![land()]);
    for name in ["self.land", "cls.land", "str.land", "print.land", "__name__.land", "host.json.land", "host().land", "land"] {
        assert_eq!(answer(&ctx, name, calls, Language::Python), None, "{name}");
    }
    assert_eq!(answer(&ctx, "__host__.land", calls, Language::Python), linked());
    assert_eq!(answer(&ctx, "host.missing", calls, Language::Python), Some(None));
    assert_eq!(answer(&ctx, "host.land", ReferenceKind::FunctionRef, Language::Python), None);
    assert_eq!(answer(&ctx, "host.land", calls, Language::Typescript), None);
    let unread = context_of(vec![land()]);
    assert_eq!(answer(&unread, "host.land", calls, Language::Python), None);
}

#[test]
fn zut_runtime_global_without_a_target_takes_no_lone_method_guess() {
    for (source, expected) in [
        ("host: object\ndef caller():\n    host.work()\n", None),
        ("host = make()\ndef caller():\n    host.work()\n", Some("method".to_string())),
    ] {
        let ctx = project(source, vec![python("method", NodeKind::Method, "work", "svc.py", 2)]);
        let r = uref("caller", "host.work", EdgeKind::Calls.into(), "caller.py", Language::Python, 3);
        let found = ReferenceResolver::new(&ctx).resolve_one(&r);
        assert_eq!(found.map(|m| m.target_node_id), expected, "{source:?}");
    }
}
