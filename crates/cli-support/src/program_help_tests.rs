// codechi:test rit
use crate::program_help;
use shared::PROGRAM_NAME;

#[test]
fn zut_program_help_matches_commander_non_tty_output() {
    let expected = format!("Usage: {PROGRAM_NAME} [options] [command]\n")
        + r#"
Code intelligence and knowledge graph for any codebase

Options:
  -V, --version                            output the version number
  --color                                  force ANSI colors even when stdout is
                                           not a TTY
  --no-color                               disable ANSI colors (NO_COLOR env is
                                           also honored)
  -h, --help                               display help for command

Commands:
  init [options] [path]                    Initialize Ting in a project
                                           directory and build the initial index
  uninit [options] [path]                  Remove Ting's files from this
                                           folder's index and keep anything else
  index [options] [path]                   Rebuild the full index from scratch
                                           (same result as a fresh init)
  sync [options] [path]                    Sync changes since last index
  status [options] [path]                  Show index status and statistics
  stats [options]                          Sum the recorded tokens-saved
                                           estimates
  query [options] <search>                 Search for symbols in the codebase
  explore [options] <query...>             Explore an area: relevant symbols'
                                           source + call paths in one shot (same
                                           output as the explore MCP tool)
  context [options] <task...>              Build context for a task: relevant
                                           symbols, relationships, and code
                                           blocks
  node [options] [name]                    One symbol's source + caller/callee
                                           trail, or read a file with line
                                           numbers + dependents (same output as
                                           the node MCP tool)
  files [options]                          Show project file structure from the
                                           index
  tests [options]                          List indexed test files and levels
  daemon|daemons [options]                 Show the running Ting MCP server (one
                                           per machine) and optionally stop it
  unlock [path]                            Remove a stale lock file that is
                                           blocking indexing
  callers [options] <symbol>               Find all functions/methods that call
                                           a specific symbol
  callees [options] <symbol>               Find all functions/methods called by
                                           a specific symbol
  impact [options] <symbol>                Analyze what code is affected by
                                           changing a symbol
  implementations [options] <symbol>       List the types that implement or
                                           extend a trait, interface or class
  affected [options] [files...]            Find test files affected by changed
                                           source files
  cycles [options] [path]                  List circular imports between files
                                           (exits 1 when there are any)
  version                                  Print the installed Ting version
                                           (also: -v, --version)
  checkpoint [options] [path]              Show the workspace state the index
                                           reflects (git HEAD,
                                           uncommitted-change hash, files
                                           pending); exit 0 fresh, 3 not fresh
  project                                  List, seed, pin, unpin or unregister
                                           the projects Ting manages
  grep [options] <pattern>                 Search every indexed file, with each
                                           hit grouped under its enclosing
                                           symbol and the groups ranked by
                                           incoming edges
  blast [options]                          List the symbols and files that
                                           depend on the lines changed since a
                                           base ref, grouped by directory
  orphans [options]                        List the symbols added since the
                                           merge base of a base ref and HEAD
                                           with no callers found
  suspects [options]                       List call edges the resolver bound by
                                           name only (std-collision (Rust and
                                           Swift), missing-import,
                                           several-definitions, low-confidence).
                                           Edge confidence is a ranking of how
                                           the edge was bound, not a
                                           probability.
  symbol [options] <symbol>                One symbol's place, byte span, file
                                           hash and source, by id or name (same
                                           answer as the symbol MCP tool)
  symbols-in [options] <file>              Every symbol of one file with its
                                           lines and byte spans, and the file's
                                           hash (same answer as the symbols_in
                                           MCP tool)
  changed [options] <paths...>             Re-read changed files into the index
                                           now and list the paths accepted and
                                           refused (same answer as the changed
                                           MCP tool)
  parse-check [options] <path>             Check whether the text on stdin
                                           parses as the given file, and where
                                           each error is (same answer as the
                                           parse_check MCP tool)
  references [options] <symbol>            Every place where one symbol's own
                                           name is written, so that replacing
                                           each span renames it (same answer as
                                           the references MCP tool)
  reachable [options] <symbol>             Who reaches one symbol: each use the
                                           index counts, and whether a caller
                                           may sit outside this folder (same
                                           answer as the reachable MCP tool)
  orphaned-by [options] <symbols...>       Which further symbols deleting a set
                                           of symbols would leave unreached
                                           (same answer as the orphaned_by MCP
                                           tool)
  module-path [options] <file> <language>  How other files name one file's items
                                           (same answer as the module_path MCP
                                           tool)
  imports [options] <file>                 Each import statement in one file, at
                                           any depth, in order (same answer as
                                           the imports MCP tool)
  inline-check [options] <symbol>          Whether one function or method can be
                                           inlined (same answer as the
                                           inline_check MCP tool)
"#
        + &format!("  install [options]                        Place the {PROGRAM_NAME} binary in\n")
        + r#"                                           ~/.local/bin and wire it into the
                                           detected harnesses
  uninstall [options]                      Remove exactly what install placed
  help [command]                           display help for command
"#;
    assert_eq!(program_help(), expected);
}
