// codechi:test rit
//! Fork kotlin.ts:123-124 at 4fdda779, the `val` binding test.

use super::kotlin_binding_is_val::kotlin_binding_is_val;
use super::kotlin_test_support::{nodes_of_kind, parse_kotlin};
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn zut_val_is_val_and_var_is_not() {
    let source = "val a = 1\nvar b = 2\nconst val C = 3\n";
    let tree = parse_kotlin(source);
    let got: Vec<bool> = nodes_of_kind(tree.root_node(), "property_declaration")
        .into_iter()
        .map(|p| kotlin_binding_is_val(p, &WalkSource::utf8(source)))
        .collect();
    assert_eq!(got, [true, false, true]);
}
