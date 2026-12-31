// codechi:test zit
//! The declarations around a line.

use super::enclosing_declarations::enclosing_declarations;
use crate::context::MemoryContext;
use crate::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn only_declaration_kinds_spanning_the_line() {
    let mut ctx = MemoryContext::default();
    for (id, kind, start, end) in [
        ("class", NodeKind::Class, 1, 10),
        ("method", NodeKind::Method, 3, 5),
        ("later", NodeKind::Function, 6, 8),
        ("var", NodeKind::Variable, 1, 10),
    ] {
        let mut n = node(id, kind, id, id, "f.rs", Language::Rust, start);
        n.end_line = end;
        ctx.add_node(n);
    }
    let ids = |line| {
        enclosing_declarations("f.rs", line, &ctx)
            .into_iter()
            .map(|n| n.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(4), ["class", "method"]);
    assert_eq!(ids(5), ["class", "method"]);
    assert_eq!(ids(7), ["class", "later"]);
    assert_eq!(ids(11), Vec::<String>::new());
}
