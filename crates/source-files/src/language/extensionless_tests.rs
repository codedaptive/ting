use super::extensionless;

#[test]
fn checks_only_the_nonempty_base_name() {
    for (path, expected) in [
        ("bin/codeteam-land", true),
        ("v1.2/codeteam-land", true),
        ("codeteam-land", true),
        ("bin/run.py", false),
        (".bashrc", true),
        (".pythonrc", true),
        ("v1.2/land", true),
        ("a.", false),
        ("src/", false),
        ("", false),
    ] {
        assert_eq!(extensionless(path), expected, "{path:?}");
    }
}
