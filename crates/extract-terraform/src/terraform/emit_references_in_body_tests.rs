// codechi:test zut
use super::test_support::*;

#[test]
fn body_references_come_in_breadth_first_order_across_attributes_and_nested_blocks() {
    // The nested block's attribute is a level deeper than the second attribute, so the fork's queue reaches it last.
    let code = "resource \"t\" \"n\" {\n  inner {\n    a = var.nested\n  }\n  b = var.top\n}\n";
    assert_eq!(ref_names(&run("main.tf", code)), ["var.top", "var.nested"]);
}

#[test]
fn references_in_a_declaring_block_come_from_its_node_on_their_variable_expression() {
    let result = run("main.tf", "output \"o\" {\n  value = [var.a]\n}\n");
    let r = reference(&result, "var.a");
    assert_eq!(r.from_node_id, qualified(&result, "output.o").id);
    assert_eq!((r.line, r.column), (2, 11));
}

#[test]
fn scoped_module_references_are_kept_outside_state_migration_and_assert_blocks() {
    let kept = run("main.tf", "output \"o\" {\n  value = module.m.x\n}\n");
    assert_eq!(ref_names(&kept), ["module.m", "module.m:output.x"]);
    let dropped = run("main.tf", "moved {\n  from = module.m.x\n}\n");
    assert_eq!(ref_names(&dropped), ["module.m"]);
}

#[test]
fn a_column_counts_utf16_units() {
    let result = run("main.tf", "output \"o\" {\n  value = \"\u{e9}\u{1F600}${var.a}\"\n}\n");
    assert_eq!(reference(&result, "var.a").column, 16);
}
