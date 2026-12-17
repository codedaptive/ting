// codechi:test zit
use super::{harness::Harness, pick_harnesses::pick_harnesses};

#[test]
fn zut_picker_defaults_toggles_and_selects_all() {
    let detected = [Harness::Claude, Harness::Codex, Harness::Cursor];
    for (input, expected) in [("\n", vec!["claude", "codex", "cursor"]), ("1, 3\n\n", vec!["codex"]), ("1 2 3\na\n\n", vec!["claude", "codex", "cursor"]), ("", vec!["claude", "codex", "cursor"])] {
        let mut out = Vec::new();
        let selected = pick_harnesses(&detected, &mut input.as_bytes(), &mut out);
        assert_eq!(selected.iter().map(|h| h.id()).collect::<Vec<_>>(), expected);
        let text = String::from_utf8(out).unwrap();
        assert_eq!(text.lines().nth(1), Some("  [x] 1. claude"), "{text}");
    }
}
