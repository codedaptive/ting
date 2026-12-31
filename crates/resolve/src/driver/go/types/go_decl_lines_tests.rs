// codechi:test zit
use super::go_decl_lines;
use super::go_types_fixture::go_node;
use ::shared::NodeKind;

#[test]
fn takes_the_node_lines_without_comments() {
    // Fork name-matcher.ts:25962-25966, 26008-26011.
    let lines: Vec<String> = ["x", "type Ptr = *Base // ptr", "  /* a */ b", "y"].map(String::from).to_vec();
    let n = go_node("ptr", NodeKind::TypeAlias, "Ptr", "a.go", (2, 3), 5);
    assert_eq!(go_decl_lines(&n, Some(&lines), true), ["Ptr = *Base ", "   b"]);
    assert_eq!(go_decl_lines(&n, Some(&lines), false), ["type Ptr = *Base ", "   b"]);
    assert!(go_decl_lines(&n, None, true).is_empty());
}
