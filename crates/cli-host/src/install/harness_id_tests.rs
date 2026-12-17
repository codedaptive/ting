// codechi:test zut
use super::harness::Harness;

#[test]
fn zut_ids_are_the_command_line_names() {
    assert_eq!(Harness::ALL.map(Harness::id), ["claude", "codex", "cursor"]);
}
