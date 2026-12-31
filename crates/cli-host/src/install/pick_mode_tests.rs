// codechi:test zit
use super::{install_mode::InstallMode, pick_mode::pick_mode};

#[test]
fn zut_mode_choices_and_default() {
    for (input, expected) in [("1\n", 1), ("2\n", 2), ("3\n", 3), ("\n", 3), ("unknown\n", 3), ("", 3)] {
        let mode = pick_mode(&mut input.as_bytes(), &mut Vec::new());
        assert!(matches!((expected, mode), (1, InstallMode::Skill) | (2, InstallMode::Mcp) | (3, InstallMode::Both)));
    }
}
