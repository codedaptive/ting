// codechi:test rit
//! The type parameters in scope at a declaration.

use std::collections::HashSet;

use super::type_parameter_memo::TypeParameterMemo;
use super::type_parameters_in_scope::type_parameters_in_scope;
use crate::context::MemoryContext;
use crate::test_support::node;
use ::shared::{Language, Node, NodeKind};

const CSHARP: &str = "namespace N
{
    public class Box<T>
    {
        void Put<U>(T item, U tag) {}
    }
    public class Plain
    {
        void Go(int x) {}
    }
}";

const JAVA: &str = "class Util {
    static <T> T max(T a, T b) { return a; }
}";

fn declaration(file: &str, lang: Language, kind: NodeKind, name: &str, lines: (u32, u32)) -> Node {
    Node {
        end_line: lines.1,
        ..node(name, kind, name, name, file, lang, lines.0)
    }
}

#[test]
fn type_parameters_in_scope_collects_the_node_and_its_enclosing_declarations() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.cs", CSHARP);
    ctx.add_file("Util.java", JAVA);
    let cs = |kind, name, lines| declaration("A.cs", Language::Csharp, kind, name, lines);
    let java = |kind, name, lines| declaration("Util.java", Language::Java, kind, name, lines);
    let nodes = [
        cs(NodeKind::Namespace, "N", (1, 11)),
        cs(NodeKind::Class, "Box", (3, 6)),
        cs(NodeKind::Method, "Put", (5, 5)),
        cs(NodeKind::Class, "Plain", (7, 10)),
        cs(NodeKind::Method, "Go", (9, 9)),
        java(NodeKind::Class, "Util", (1, 3)),
        java(NodeKind::Method, "max", (2, 2)),
    ];
    for n in &nodes {
        ctx.add_node(n.clone());
    }
    for (at, expected) in [
        (&nodes[2], &["T", "U"][..]),
        (&nodes[6], &["T"][..]),
        (&nodes[4], &[][..]),
    ] {
        let expected: HashSet<String> = expected.iter().map(ToString::to_string).collect();
        assert_eq!(
            type_parameters_in_scope(at, &ctx, &TypeParameterMemo::default()),
            expected,
            "{}",
            at.name
        );
    }
}
