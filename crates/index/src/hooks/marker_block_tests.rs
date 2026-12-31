// codechi:test zut
use super::marker_block::marker_block;
use ::shared::PROGRAM_NAME;

#[test]
fn names_its_root_and_quotes_it_for_sh() {
    let block = marker_block("/r/it's here");
    let lines: Vec<&str> = block.lines().collect();
    assert_eq!(lines.first(), Some(&"# >>> ccting sync hook >>>"));
    assert_eq!(lines.last(), Some(&"# <<< ccting sync hook <<<"));
    assert!(lines.contains(&"# ccting-root: /r/it's here"));
    let run = format!("  ( {PROGRAM_NAME} sync '/r/it'\\''s here' >/dev/null 2>&1 & ) >/dev/null 2>&1");
    assert!(lines.contains(&run.as_str()), "{block}");
    assert_eq!(lines.len(), 9);
}

#[test]
fn run_later_commands_and_the_hint_name_the_program() {
    let block = marker_block("/r");
    assert!(block.contains(&format!("if command -v {PROGRAM_NAME} >/dev/null 2>&1; then")), "{block}");
    assert!(block.lines().any(|line| line == format!("  ( {PROGRAM_NAME} sync '/r' >/dev/null 2>&1 & ) >/dev/null 2>&1")), "{block}");
    assert!(block.contains(&format!("remove with `{PROGRAM_NAME} uninit`")), "{block}");
    let commands: Vec<&str> = block.lines().filter(|line| !line.starts_with("# >>>") && !line.starts_with("# <<<")).collect();
    assert!(commands.iter().all(|line| !line.contains("codegraph sync") && !line.contains("codegraph uninit")), "{block}");
}
