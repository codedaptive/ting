// codechi:test zut
//! `normalize_span`.

use super::normalize_span::normalize_span;

#[test]
fn makes_the_repo_relative_shape_the_index_stores() {
    assert_eq!(normalize_span("src\\lib\\a.ts"), "src/lib/a.ts");
    assert_eq!(normalize_span("././src//lib///a.ts/"), "src/lib/a.ts");
    assert_eq!(normalize_span(".//a"), "/a");
    assert_eq!(normalize_span("a/"), "a");
    assert_eq!(normalize_span("./"), "");
}
