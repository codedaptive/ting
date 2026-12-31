// codechi:test rit
use super::collect_references;
use super::test_support::*;
use ::extract_base::tree_sitter::WalkSource;

fn names(source: &str) -> Vec<String> {
    with_first(source, "expression", |expr| {
        collect_references(expr, &WalkSource::utf8(source)).into_iter().map(|(_, name)| name).collect()
    })
}

#[test]
fn references_come_in_breadth_first_order() {
    // var.shallow sits two levels above var.deep, so the fork's queue reaches it first.
    assert_eq!(names("x = [[var.deep], var.shallow]\n"), ["var.shallow", "var.deep"]);
}

#[test]
fn function_arguments_conditionals_templates_and_for_expressions_are_scanned() {
    assert_eq!(names("x = merge(local.a, { k = data.t.n.id })\n"), ["local.a", "data.t.n"]);
    assert_eq!(names("x = var.on ? aws_x.a.id : aws_x.b.id\n"), ["var.on", "aws_x.a", "aws_x.b"]);
    assert_eq!(names("x = \"${local.prefix}-app\"\n"), ["local.prefix"]);
    assert_eq!(names("x = [for n in var.names : upper(n)]\n"), ["var.names"]);
}

#[test]
fn each_reference_is_positioned_on_its_variable_expression() {
    let source = "x = f(var.a)\n";
    let start = with_first(source, "expression", |expr| {
        collect_references(expr, &WalkSource::utf8(source)).into_iter().map(|(n, _)| n.start_byte()).collect::<Vec<_>>()
    });
    assert_eq!(start, [6]);
}
