// codechi:test zut
use super::branch_shape;

fn shape(lines: &[&str]) -> (bool, bool) {
    branch_shape(&lines.iter().map(|l| l.as_bytes().to_vec()).collect::<Vec<_>>())
}

#[test]
fn whole_statements_are_neither_damaged_nor_unbalanced() {
    assert_eq!(shape(&["int x = 1;", "f(x);"]), (false, true));
    assert_eq!(shape(&[]), (false, true));
}

#[test]
fn fragments_and_unbalanced_braces_are_damaged() {
    assert_eq!(shape(&["} else if (a) {"]), (true, true));
    assert_eq!(shape(&["else if (a) { x(); }"]), (true, true));
    assert_eq!(shape(&["if (a)"]), (true, true));
    assert_eq!(shape(&["else if (b)"]), (true, true));
    assert_eq!(shape(&["|| (h == NULL)"]), (true, true));
    assert_eq!(shape(&["isEmpty(s) ||"]), (true, true));
    assert_eq!(shape(&["void f(void) {"]), (true, false));
    assert_eq!(shape(&["g(a,"]), (true, false));
}
