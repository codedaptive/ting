// codechi:test rit
use super::longest_declaration;
use super::pascal_fixture::pnode;
use ::shared::{Node, NodeKind};

fn spanning(id: &str, lines: u32) -> Node {
    let n = pnode(id, NodeKind::Class, "TFoo", "TFoo", "a.pas", 5);
    Node { end_line: 5 + lines, ..n }
}

#[test]
fn zut_longest_declaration() {
    let rows: [(Vec<Node>, Option<&str>); 4] = [
        (vec![spanning("forward", 0), spanning("full", 10)], Some("full")),
        (vec![spanning("first", 3), spanning("second", 3)], Some("first")),
        (vec![spanning("only", 0)], Some("only")),
        (vec![], None),
    ];
    for (classes, expected) in rows {
        assert_eq!(longest_declaration(&classes).map(|n| n.id.as_str()), expected, "{expected:?}");
    }
}
