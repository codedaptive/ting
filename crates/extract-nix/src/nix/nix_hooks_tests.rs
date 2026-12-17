// codechi:test zut
use super::test_support::{kinds_and_names, ref_names, run};
use ::shared::{EdgeKind, NodeKind};

#[test]
fn constructs_without_a_hook_are_walked_through_to_their_children() {
    let result = run("with pkgs; assert c; if c then f 1 else { a = 1; }");
    assert_eq!(kinds_and_names(&result), [(NodeKind::Variable, "a")]);
    assert_eq!(ref_names(&result, EdgeKind::Calls), ["f"]);
}
