// codechi:test zut
use super::install_changed_line;

#[test]
fn install_changed_line_matches_the_fork_exactly() {
    assert_eq!(install_changed_line("Install removed (/tmp/exe is gone)"), "[Ting daemon] Install removed (/tmp/exe is gone); exiting so the next session starts a server from the current install.");
}
