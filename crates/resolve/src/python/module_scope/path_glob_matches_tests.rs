use super::path_glob_matches;

#[test]
fn zut_path_glob_matches() {
    for (pattern, path, expected) in [
        ("bin/**/die.py", "bin/die.py", true),
        ("bin/**/die.py", "bin/core/die.py", true),
        ("bin/**/die.py", "bin/core/sub/die.py", true),
        ("bin/*/die.py", "bin/core/sub/die.py", false),
        ("share/d*e.py", "share/die.py", true),
        ("share/d*e.py", "share/de.py", true),
        ("share/die.py", "share/dieXpy", false),
        ("share/die.py", "other/share/die.py", false),
        ("share/die.py", "share/notdie.py", false),
    ] {
        assert_eq!(path_glob_matches(pattern, path), expected, "{pattern} vs {path}");
    }
}
