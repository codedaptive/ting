// codechi:test zut
use super::rust_line_path::rust_line_path;

fn path(line: &str, name: &str) -> Option<(Vec<String>, String)> {
    let column = line.rfind(name).unwrap_or(0);
    rust_line_path(line, column, name)
}

fn segs(prefix: &[&str], last: &str) -> Option<(Vec<String>, String)> {
    Some((prefix.iter().map(|s| s.to_string()).collect(), last.to_string()))
}

#[test]
fn a_name_after_a_path_at_its_column() {
    assert_eq!(path("pub fn f() -> crate::error::Result<()> {", "Result"), segs(&["crate"], "error"));
    assert_eq!(path("let x: io::Result<u8>;", "Result"), segs(&[], "io"));
    assert_eq!(path("fn f() -> <T as Tr>::Err {", "Err"), segs(&[], ""));
}

#[test]
fn a_name_the_line_writes_only_through_a_path_elsewhere() {
    let line = "jsont::SubMatch { a: 1 }";
    assert_eq!(rust_line_path(line, 0, "SubMatch"), segs(&[], "jsont"));
    assert_eq!(rust_line_path("let s = Result::Ok(x);", 8, "Ok"), segs(&[], "Result"));
}

#[test]
fn a_bare_mention_is_no_path() {
    assert_eq!(path("fn f() -> Result<()> {", "Result"), None);
    assert_eq!(rust_line_path("io::Result + Result", 0, "Result"), None);
}
