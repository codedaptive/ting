// codechi:test zut
use super::marker_block_with::marker_block_with;
use ::shared::PROGRAM_NAME;

#[test]
fn names_the_run_later_program_on_both_command_lines_only() {
    let block = marker_block_with("/r", "unattended-x");
    let lines: Vec<&str> = block.lines().collect();
    assert!(lines.contains(&"if command -v unattended-x >/dev/null 2>&1; then"));
    assert!(lines.contains(&"  ( unattended-x sync '/r' >/dev/null 2>&1 & ) >/dev/null 2>&1"));
    assert!(lines.iter().any(|line| line.contains(&format!("remove with `{PROGRAM_NAME} uninit`"))));
    assert_eq!(lines.iter().filter(|line| line.contains("unattended-x")).count(), 2);
    assert_eq!(lines.len(), 9);
}
