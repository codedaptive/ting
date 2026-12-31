// codechi:test zut
use super::extends_clause::extends_clause;

fn clause(decl: &str) -> Option<String> {
    extends_clause(decl).map(|c| c.split_whitespace().collect::<Vec<_>>().join(" "))
}

#[test]
fn zut_implements_ends_the_clause() {
    assert_eq!(clause("class Child extends Base implements Peer {"), Some("Base".into()));
}

#[test]
fn zut_type_parameter_bound_is_skipped() {
    assert_eq!(clause("class Box<T extends Store> extends Store {"), Some("Store".into()));
}

#[test]
fn zut_type_argument_is_blanked() {
    assert_eq!(clause("class X extends Base<Peer> implements Peer {"), Some("Base".into()));
}

#[test]
fn zut_header_spans_lines() {
    assert_eq!(clause("class Wide\n  extends Store\n{\n  save() {}\n}"), Some("Store".into()));
}

#[test]
fn zut_brace_in_type_parameter_is_not_the_body() {
    assert_eq!(clause("class Q<T extends { id: number }> extends Repo<T> {"), Some("Repo".into()));
}

#[test]
fn zut_decorator_before_the_class() {
    assert_eq!(clause("@Component({ selector: 'x' })\nexport class Foo extends Base {"), Some("Base".into()));
}

#[test]
fn zut_class_extending_nothing_has_an_empty_clause() {
    assert_eq!(clause("class Plain implements Peer {"), Some(String::new()));
}

#[test]
fn zut_extends_in_the_body_is_not_the_header() {
    assert_eq!(clause("class Plain {\n  extends() {}\n}"), Some(String::new()));
}

#[test]
fn zut_no_class_keyword() {
    assert_eq!(clause("function make() {"), None);
}
