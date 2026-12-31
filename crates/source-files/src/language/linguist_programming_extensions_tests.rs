// codechi:test zut
use super::linguist_programming_extensions::LINGUIST_PROGRAMMING_EXTENSIONS as EXTENSIONS;

#[test]
fn extensions_are_strictly_sorted_lowercase_dot_suffixes() {
    for pair in EXTENSIONS.windows(2) {
        assert!(pair[0] < pair[1], "{pair:?}");
    }
    for extension in EXTENSIONS {
        assert!(extension.starts_with('.'), "{extension}");
        assert_eq!(*extension, extension.to_lowercase(), "{extension}");
    }
}

#[test]
fn programming_table_includes_code_and_excludes_data() {
    for (extension, expected) in [(".zig", true), (".pl", true), (".md", false), (".json", false), (".toml", false)] {
        assert_eq!(EXTENSIONS.binary_search(&extension).is_ok(), expected, "{extension}");
    }
}
