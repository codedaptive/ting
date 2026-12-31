// codechi:test zut
use super::simple_binding::simple_binding;

#[test]
fn a_name_alone_with_its_mut_and_ref() {
    assert_eq!(simple_binding("  mut x ", false), Some(("x", 6)));
    assert_eq!(simple_binding("ref mut y", true), Some(("y", 8)));
    assert_eq!(simple_binding("ref y", false), None);
    assert_eq!(simple_binding("Some(x)", true), None);
    assert_eq!(simple_binding("(a, b)", true), None);
}
