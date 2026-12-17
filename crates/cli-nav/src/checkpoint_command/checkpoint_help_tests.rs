// codechi:test zut
use super::checkpoint_help::checkpoint_help;

#[test]
fn help_has_commander_layout_and_fork_descriptions() {
    // Commander 14: the description wrapped at 80 columns; the flag column padded to the longest flag plus two
    // (column 14), each option description wrapped at 80 with its continuation under that column.
    let expected = "checkpoint [options] [path]\n\n\
        Show the workspace state the index reflects (git HEAD, uncommitted-change hash,\n\
        files pending); exit 0 fresh, 3 not fresh\n\n\
        Options:\n\
        \x20 --fresh     Bring the index up to date with the working tree first (bounded by\n\
        \x20             CCTING_FRESH_TIMEOUT_MS, default 30000); a sync still running\n\
        \x20             at the bound is waited for after printing, before exit (bounded by\n\
        \x20             CCTING_FRESH_SETTLE_TIMEOUT_MS, default 600000)\n\
        \x20 -j, --json  Output as JSON\n\
        \x20 -h, --help  display help for command\n";
    assert_eq!(checkpoint_help(), format!("Usage: {} {expected}", shared::PROGRAM_NAME));
}
