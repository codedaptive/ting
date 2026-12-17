// codechi:test zit
//! `passes_field_filters`.

use crate::search::query::passes_field_filters;
use crate::search::query::FieldFilters;

fn filters(paths: &[&str], names: &[&str]) -> FieldFilters {
    FieldFilters {
        paths: paths.iter().map(|v| v.to_string()).collect(),
        names: names.iter().map(|v| v.to_string()).collect(),
    }
}

#[test]
fn ors_within_a_family_and_ands_across() {
    let f = filters(&["src/api", "lib/"], &["handler"]);
    assert!(passes_field_filters("RequestHandler", "SRC/API/x.ts", &f));
    assert!(passes_field_filters("RequestHandler", "lib/y.ts", &f));
    assert!(!passes_field_filters("RequestHandler", "test/z.ts", &f));
    assert!(!passes_field_filters("Request", "src/api/x.ts", &f));
}

#[test]
fn path_only_and_literal_percent() {
    let f = filters(&["100%"], &[]);
    assert!(passes_field_filters("x", "docs/100%/a.md", &f));
    assert!(!passes_field_filters("x", "docs/1000/a.md", &f));
}
