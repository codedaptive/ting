// codechi:test zut
//! Help text (fork 4fdda779 src/bin/codegraph.ts:2905-2911).

use super::implementations_help;
use ::shared::PROGRAM_NAME;

#[test]
fn zut_help_is_commanders_wrapped_text() {
    assert_eq!(implementations_help(), format!(concat!(
        "Usage: {} implementations [options] <symbol>\n\n",
        "List the types that implement or extend a trait, interface or class\n\n",
        "Options:\n",
        "  -p, --path <path>     Project path\n",
        "  -f, --file <path>     Narrow definitions by file path or suffix (no match:\n",
        "                        show all with a note)\n",
        "  -d, --depth <number>  Levels of subtypes to list, 1-6 (1: direct implementors\n",
        "                        only) (default: \"1\")\n",
        "  -j, --json            Output as JSON\n",
        "  -h, --help            display help for command\n",
    ), PROGRAM_NAME));
}
