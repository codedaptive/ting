// codechi:test zut
use super::is_rust_assoc_binding::is_rust_assoc_binding;

fn at(line: &str, name: &str) -> bool {
    is_rust_assoc_binding(line, line.find(name).unwrap_or(0), name)
}

#[test]
fn a_binding_inside_a_traits_arguments() {
    assert!(at("fn f() -> impl Iterator<Item = &str> {", "Item"));
    assert!(at("fn g<R: Readable<Storage = S>>() {}", "Storage"));
    assert!(at("x: Box<dyn Writable<M: 'static>>", "M"));
}

#[test]
fn a_value_a_comparison_or_a_parameter_is_no_binding() {
    assert!(!at("let Item = 3;", "Item"));
    assert!(!at("if a < Item == b {", "Item"));
    assert!(!at("f(Item: u8)", "Item"));
    assert!(!at("Vec<Item>", "Item"));
}
