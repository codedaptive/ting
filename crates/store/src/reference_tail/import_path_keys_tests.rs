// codechi:test zut
//! Import retry keys preserve the fork's raw path segments and insertion order.

use super::import_path_keys;

#[test]
fn retry_keys_import_names_precede_stems_and_the_folder_precedes_the_file() {
    for (path, expected) in [
        ("src/pages/Team.tsx", vec!["pages", "Team.tsx", "Team"]),
        ("ui/index.ts", vec!["ui", "index.ts", "index"]),
        (
            "pkg.v2/types.d.ts",
            vec!["pkg.v2", "pkg", "types.d.ts", "types"],
        ),
        ("cfg/.eslintrc.js", vec!["cfg", ".eslintrc.js", ".eslintrc"]),
        ("foo/foo", vec!["foo"]),
        ("foo/foo.ts", vec!["foo", "foo.ts"]),
        ("b.h", vec!["b.h", "b"]),
    ] {
        assert_eq!(import_path_keys(path), expected, "{path}");
    }
}

#[test]
fn retry_keys_import_paths_are_not_normalized_or_trimmed() {
    for (path, expected) in [
        ("", vec![""]),
        ("/", vec![""]),
        ("a/", vec!["a", ""]),
        ("a//", vec![""]),
        ("a//b.ts", vec!["", "b.ts", "b"]),
        ("./x", vec![".", "x"]),
        ("../..", vec!["..", "."]),
        (r"src\b.ts", vec![r"src\b.ts", r"src\b"]),
    ] {
        assert_eq!(import_path_keys(path), expected, "{path:?}");
    }
}
