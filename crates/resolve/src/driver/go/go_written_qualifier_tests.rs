// codechi:test zut
use super::go_written_qualifier;

#[test]
fn the_package_right_before_the_name_at_its_column() {
    // Fork name-matcher.ts:3122.
    assert_eq!(go_written_qualifier("func f(h http.Handler)", 14, "Handler"), Some("http"));
}

#[test]
fn a_variadic_qualifier_reads_through_the_ellipsis() {
    // Fork name-matcher.ts:3119-3122: `...chunks.Meta` is written through `chunks`.
    assert_eq!(go_written_qualifier("f(...chunks.Meta)", 12, "Meta"), Some("chunks"));
}

#[test]
fn a_field_chain_has_no_package_qualifier() {
    // Fork name-matcher.ts:3122: the qualifier may not follow a `.`.
    assert_eq!(go_written_qualifier("x := a.b.Handler", 9, "Handler"), None);
}

#[test]
fn off_its_column_the_lines_only_selector_spelling_names_the_package() {
    // Fork name-matcher.ts:3123.
    assert_eq!(go_written_qualifier("v := pkg.Name", 0, "Name"), Some("pkg"));
}

#[test]
fn off_its_column_a_bare_spelling_on_the_line_leaves_it_unqualified() {
    // Fork name-matcher.ts:3122-3123.
    assert_eq!(go_written_qualifier("v := Name + pkg.Name", 0, "Name"), None);
}

#[test]
fn a_word_starting_with_a_number_is_no_qualifier() {
    // Fork name-matcher.ts:3122-3123, `[A-Za-z_]\w*`.
    assert_eq!(go_written_qualifier("v := 9pkg.Name", 0, "Name"), None);
}
