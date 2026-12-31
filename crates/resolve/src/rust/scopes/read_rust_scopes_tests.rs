// codechi:test zut
use super::read_rust_scopes::read_rust_scopes;

#[test]
fn a_file_is_read_for_its_lines_functions_and_impls_with_comments_blanked() {
    let s = read_rust_scopes("// fn hidden() {}\nimpl S {\n    fn f(&self) {}\n}\n");
    assert_eq!(s.line_starts, [0, 18, 27, 46, 48]);
    assert_eq!(s.fns.len(), 1);
    assert_eq!(s.impls.len(), 1);
    assert!(s.code.starts_with(&format!("{}\nimpl", " ".repeat(17))));
    assert_eq!(s.events.len(), 4);
    assert!(s.bindings.get().is_none());
}
