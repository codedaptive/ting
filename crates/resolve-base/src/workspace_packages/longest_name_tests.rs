// codechi:test zut
//! The longest package name that is a whole-segment prefix of the import path.

use super::longest_name::longest_name;

fn pick(import_path: &str, names: &[&str]) -> Option<String> {
    let owned: Vec<String> = names.iter().map(|n| n.to_string()).collect();
    longest_name(import_path, owned.iter()).cloned()
}

#[test]
fn the_longest_whole_segment_prefix_wins() {
    assert_eq!(
        pick("@scope/ui/core/x", &["@scope/ui", "@scope/ui/core"]).as_deref(),
        Some("@scope/ui/core")
    );
    assert_eq!(
        pick("@scope/ui", &["@scope/ui", "@scope"]).as_deref(),
        Some("@scope/ui")
    );
}

#[test]
fn a_prefix_inside_a_segment_does_not_match() {
    assert_eq!(pick("@scope/ui-kit", &["@scope/ui"]), None);
    assert_eq!(pick("other", &["@scope/ui"]), None);
}
