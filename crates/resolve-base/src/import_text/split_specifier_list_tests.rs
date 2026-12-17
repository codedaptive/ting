// codechi:test zut
//! Specifier lists split on commas outside string names.

use super::split_specifier_list::split_specifier_list;

#[test]
fn splits_on_top_level_commas() {
    assert_eq!(split_specifier_list("a, b as c,d"), ["a", " b as c", "d"]);
    assert_eq!(split_specifier_list("a,"), ["a", ""]);
    assert_eq!(split_specifier_list(""), [""]);
}

#[test]
fn a_comma_inside_a_string_name_does_not_split() {
    assert_eq!(
        split_specifier_list(r#""a,b" as c, 'd,e'"#),
        [r#""a,b" as c"#, " 'd,e'"]
    );
    assert_eq!(
        split_specifier_list(r#""a\",b" as c, d"#),
        [r#""a\",b" as c"#, " d"]
    );
}
