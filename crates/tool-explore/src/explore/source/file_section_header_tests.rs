// codechi:test zut
use super::*;
#[test]
fn section_delimiter_is_stable() {
    assert_eq!(
        file_section_header("a.rs", "f(function)"),
        "**`a.rs`** — f(function)"
    );
    assert_eq!(file_section_header("a.rs", ""), "**`a.rs`**");
}
