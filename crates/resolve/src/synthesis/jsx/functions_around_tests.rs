// codechi:test rit
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

use super::functions_around::functions_around;

fn func(id: &str, start: u32, end: u32) -> Node {
    let mut n = node(id, NodeKind::Function, id, id, "src/a.jsx", Language::Jsx, start);
    n.end_line = end;
    n
}

fn ids(around: &[&Node]) -> Vec<String> {
    around.iter().map(|n| n.id.clone()).collect()
}

#[test]
fn the_functions_holding_another_innermost_first() {
    // 4fdda779 callback-synthesizer.ts:2335-2343: holding the span, not the same span, sorted by later start.
    let inner = func("inner", 3, 5);
    let (outer, mid, twin, after) = (func("outer", 1, 10), func("mid", 2, 8), func("twin", 3, 5), func("after", 11, 12));
    assert_eq!(ids(&functions_around(&[&outer, &mid, &twin, &after, &inner], &inner)), ["mid", "outer"]);
}

#[test]
fn of_two_starting_together_the_earlier_end_is_inner() {
    // 4fdda779 callback-synthesizer.ts:2342: `b.startLine - a.startLine || a.endLine - b.endLine`.
    let inner = func("inner", 3, 4);
    let (wide, narrow) = (func("wide", 2, 9), func("narrow", 2, 8));
    assert_eq!(ids(&functions_around(&[&wide, &narrow], &inner)), ["narrow", "wide"]);
}
