// codechi:test zut
use super::normalize_grep_prefix::normalize_grep_prefix;

#[test]
fn normalizes_separators_leading_dots_and_trailing_slashes() {
    assert_eq!(normalize_grep_prefix("././src\\nested///"), "src/nested");
    assert_eq!(normalize_grep_prefix("./"), "");
    assert_eq!(normalize_grep_prefix("src//nested"), "src//nested");
}
