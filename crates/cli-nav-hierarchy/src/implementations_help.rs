//! `implementations_help`: the command's help text (fork 4fdda779 src/bin/codegraph.ts:2905-2911).

use ::graph::graph::type_hierarchy::MAX_DESCENDANT_DEPTH;
use ::shared::PROGRAM_NAME;

/// Commander's 80-column help for `implementations`: descriptions start at column 24 and wrap at 56 characters.
pub(super) fn implementations_help() -> String {
    format!(
        "Usage: {PROGRAM_NAME} implementations [options] <symbol>\n\n\
         List the types that implement or extend a trait, interface or class\n\n\
         Options:\n\
         \x20 -p, --path <path>     Project path\n\
         \x20 -f, --file <path>     Narrow definitions by file path or suffix (no match:\n\
         \x20                       show all with a note)\n\
         \x20 -d, --depth <number>  Levels of subtypes to list, 1-{MAX_DESCENDANT_DEPTH} (1: direct implementors\n\
         \x20                       only) (default: \"1\")\n\
         \x20 -j, --json            Output as JSON\n\
         \x20 -h, --help            display help for command\n"
    )
}
