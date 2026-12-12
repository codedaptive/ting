// codechi:test zit
use super::{harness::Harness, pick_harnesses::pick_harnesses};

#[test]
fn zut_only_explicit_yes_selects_each_harness() {
    for (input, expected) in [
        ("y\nn\ny\n", vec![Harness::Claude, Harness::Grok]),
        ("", vec![]),
        ("\n\n\n", vec![]),
        (" YES \n", vec![Harness::Claude]),
        ("1\nY\na\n", vec![Harness::Codex]),
    ] {
        let mut out = Vec::new();
        assert_eq!(pick_harnesses(&Harness::ALL, &mut input.as_bytes(), &mut out), expected, "{input:?}");
        assert_eq!(out, b"wire claude? [y/N] wire codex? [y/N] wire grok? [y/N] ");
    }
}
