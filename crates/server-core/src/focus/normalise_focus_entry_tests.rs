// codechi:test zit
use super::{normalise_focus_entry, FocusArgError};

#[test]
fn normalises_to_posix_segments_without_a_trailing_slash() {
    for (raw, want) in [
        ("src", "src"),
        ("src/", "src"),
        ("./src//app/.", "src/app"),
        ("a/../b", "b"),
        ("src\\app", "src/app"),
        ("", "."),
        (".", "."),
        ("./", "."),
        ("a/..", "."),
    ] {
        assert_eq!(normalise_focus_entry(raw), Ok(want.to_string()), "{raw:?}");
    }
}

#[test]
fn an_absolute_directory_is_refused_naming_the_value() {
    for raw in ["/x", "C:/x", "c:\\x", "\\x"] {
        assert_eq!(
            normalise_focus_entry(raw),
            Err(FocusArgError(format!("--focus {raw} is an absolute path; give a directory relative to the repository root"))),
        );
    }
}

#[test]
fn a_directory_that_leaves_the_root_is_refused_naming_the_value() {
    for raw in ["..", "../x", "a/../..", "a/../../b"] {
        assert_eq!(
            normalise_focus_entry(raw),
            Err(FocusArgError(format!(
                "--focus {raw} leaves the repository root; give a directory inside it"
            ))),
        );
    }
}
