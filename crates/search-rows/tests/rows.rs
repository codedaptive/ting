use search_rows::{ids, node, of_kind};
use shared_model::NodeKind;

#[test]
fn rows() {
    let rows = [of_kind(NodeKind::Class, node("z", "Thing", "a.rs")), node("a", "run", "b.rs")];
    assert_eq!(ids(&rows, |n| &n.id), ["z", "a"]);
    assert_eq!(rows[0].kind, NodeKind::Class);
    assert_eq!(rows[0].qualified_name, "a.rs::Thing");
    assert_eq!(rows[1].kind, NodeKind::Function);
}
