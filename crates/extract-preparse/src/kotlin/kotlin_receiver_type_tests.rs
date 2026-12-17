// codechi:test rit
//! Fork kotlin.ts:476-496 at 4fdda779, getReceiverType.

use super::kotlin_receiver_type::kotlin_receiver_type;
use super::kotlin_test_support::{nodes_of_kind, parse_kotlin};
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn zut_the_type_before_the_dot_is_the_receiver() {
    let source = "fun Foo.bar() {}\nfun List<Int>.total(): Int = 0\nfun plain(x: Foo) {}\n";
    let tree = parse_kotlin(source);
    let got: Vec<Option<String>> = nodes_of_kind(tree.root_node(), "function_declaration")
        .into_iter()
        .map(|f| kotlin_receiver_type(f, &WalkSource::utf8(source)))
        .collect();
    assert_eq!(got, [Some("Foo".to_string()), Some("List".to_string()), None]);
}
