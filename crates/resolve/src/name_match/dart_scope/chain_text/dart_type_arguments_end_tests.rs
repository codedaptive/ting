// codechi:test zut
use super::dart_type_arguments_end;

#[test]
fn zut_dart_type_arguments_end_accepts_nested_arguments_before_a_call_or_link() {
    assert_eq!(dart_type_arguments_end("<A<B>>(x)", 0), Some(5));
    assert_eq!(dart_type_arguments_end("<A> .value", 0), Some(2));
}

#[test]
fn zut_dart_type_arguments_end_rejects_non_chain_suffix() {
    assert_eq!(dart_type_arguments_end("<A> name", 0), None);
    assert_eq!(dart_type_arguments_end("<A>", 0), None);
}

#[test]
fn zut_dart_type_arguments_end_stops_at_statement_delimiters() {
    for text in ["<A;B>(", "<A{B>(", "<A}B>(", "<A=B>("] {
        assert_eq!(dart_type_arguments_end(text, 0), None);
    }
}

#[test]
fn zut_dart_type_arguments_end_enforces_window() {
    assert_eq!(dart_type_arguments_end(&format!("<{}>(", "A".repeat(398)), 0), Some(399));
    assert_eq!(dart_type_arguments_end(&format!("<{}>(", "A".repeat(399)), 0), None);
}
