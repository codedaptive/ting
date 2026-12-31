// codechi:test zut
use super::is_static_project_path;

#[test]
fn relative_paths_written_out_are_static() {
    for path in ["./x.nix", "../common", "./pkgs/hello", "../tools/all.nix"] {
        assert!(is_static_project_path(path), "{path}");
    }
}

#[test]
fn other_roots_and_built_paths_are_not() {
    for path in [
        "x.nix",
        "/abs/x.nix",
        "<nixpkgs>",
        "./a b",
        "./a\u{A0}b",
        "./a\u{FEFF}b",
        "./${name}.nix",
        "./a;b",
        "./a\"b",
        "./a'b",
        "./(a)",
        "./[a]",
        "./<a>",
    ] {
        assert!(!is_static_project_path(path), "{path}");
    }
}
