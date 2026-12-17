// codechi:test zut
use super::get_array_value::get_array_value;

#[test]
fn an_array_value_is_read_across_lines_with_quoted_brackets_kept() {
    let section = "resolver = \"2\"\nmembers = [\n  \"a\",\n  \"b]\",\n]\nexclude = [\"x\"]";
    assert_eq!(get_array_value(section, "members").as_deref(), Some("\n  \"a\",\n  \"b]\",\n"));
    assert_eq!(get_array_value(section, "exclude").as_deref(), Some("\"x\""));
}

#[test]
fn a_missing_key_a_scalar_value_or_an_unclosed_array_is_none() {
    assert_eq!(get_array_value("members = \"a\"", "members"), None);
    assert_eq!(get_array_value("other_members = [\"a\"]", "members"), None);
    assert_eq!(get_array_value("members = [\"a\"", "members"), None);
}
