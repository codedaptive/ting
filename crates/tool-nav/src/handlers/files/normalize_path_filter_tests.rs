// codechi:test zut
use super::normalize_path_filter::normalize_path_filter;

#[test]
fn spells_a_directory_as_the_index_does() {
    // Each answer read from Node with the fork's four replaces.
    let cases = [
        ("./src", "src"),
        ("/src/", "src"),
        ("src\\lib\\", "src/lib"),
        ("..//src", "..//src"),
        (".//./src", "src"),
        (".", ""),
        ("./", ""),
        ("../x", "../x"),
        ("a/./b", "a/./b"),
        (".src", ".src"),
        ("//", ""),
        ("./.", ""),
        ("src//", "src"),
    ];
    for (given, expected) in cases {
        assert_eq!(normalize_path_filter(given), expected, "{given:?}");
    }
}
