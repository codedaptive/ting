// codechi:test zut
use super::focus_dirs_text;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn prefixes_are_joined_with_comma_space() {
    let text = focus_dirs_text(&strings(&["src/a", "lib"]), &strings(&["crates/x"]));
    assert_eq!(text, "src/a, lib");
}

#[test]
fn no_prefixes_names_the_session_entries() {
    let text = focus_dirs_text(&[], &strings(&["crates/x", "crates/y"]));
    assert_eq!(text, "crates/x, crates/y");
}
