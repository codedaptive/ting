#!/bin/sh
# The tool adapter: one command-line interface over either tool, so a query or scenario script names a tool and
# never its internals: the same script runs against both tools.
#
#   tool/tool.sh <fork|tessera> <verb> [args...]
#
# Verbs:
#   version                     one line naming the tool and its build
#   db-name                     the file name of the tool's index database in its index folder (the fork's is
#                               codegraph.db, Tessera's ccting.db); answered even when
#                               the tool is not built
#   index-folder                the name of the tool's index folder in a repo (the fork's .codegraph, Tessera's
#                               .ccting); answered even when the tool is not built
#   index <dir>                 build the index of the repo at <dir> from nothing (Tessera: init -y ., same as the fork)
#   sync <dir>                  bring the index of <dir> up to date with its working tree
#   query <dir> <tool> <args..> one query in <dir> (fork: CLI; Tessera: botlink MCP, or its CLI for the `-j` rows of
#                               search, callers, impact, files and status and for every checkpoint row); <tool> is a
#                               neutral name (explore, node, search, callers, callees, impact, files, status, grep,
#                               blast, orphans, suspects, checkpoint, and the CLI-only cli-explore, context,
#                               affected, implementations and cycles: the fork's and Tessera's CLI commands of
#                               those names, with cli-explore their `explore`)
#   mcp-query <dir> <tool> <args...> fork only: one neutral query mapped to MCP, or exit 4 without a fork call
#   cli <dir> <args...>         the tool's own CLI, unmapped (for a step no neutral verb covers)
#   call <dir> <name> <json>    one MCP tools/call of the neutral tool <name> (explore, search, status, callees, ...)
#                               in <dir>; prints the answer text (fork: codegraph_<name> through `serve --mcp`;
#                               Tessera: <name> through botlink, <json> unchanged)
#   jobs                        the index builder's jobs so far, in order: "<start|end> <kind> <root>[ <status>]",
#                               read from the state dir's builder.log (both tools); empty when there is none
#   open-dbs [server|builder]   the index databases the machine server (the default) or the builder holds open,
#                               sorted, one per line (both tools; empty when that process does not run); any other
#                               argument is a usage error
#   stop                        stop the machine server and the builder of this state dir
#
# Environment: PARITY_STATE (absolute state dir; one per run, never a tool's live one), PARITY_HOME (sandbox HOME),
# PARITY_FORK (fork only: the built checkout); optional PARITY_IDLE_MS (how long an unused database stays open; handed
# to the server as the fork's CODEGRAPH_PROJECT_IDLE_TIMEOUT_MS and Tessera's CCTING_PROJECT_IDLE_TIMEOUT_MS) and
# PARITY_COLD_BUILD_DELAY_MS (holds each cold build open that long, so a queue can be observed; handed to the builder
# as the fork's CODEGRAPH_BUILDER_COLD_BUILD_DELAY_MS and Tessera's CCTING_BUILDER_COLD_BUILD_DELAY_MS, and the hold
# takes effect only where that builder reads it). Every Tessera child also runs with CCTING_STATE_DIR (its state dir)
# and CCTING_BUILDER_EXIT_GRACE_MS=0, so its builder exits at stop, with XDG_CONFIG_HOME=PARITY_HOME/.config, so its
# config is the sandbox's, and without CODETEAM_SESSION and CCTING_TOKENS_SAVED, which would turn the tokens-saved
# line on (CODETEAM_SESSION would also name the session in Ting's savings record); the scenario gate (jobs, open-dbs,
# call) first writes the sandbox HOME's off switch, .config/ccting/config.toml (bin/ccting_config.sh), and gives 2
# when it cannot.
# Tessera: TESSERA_BIN (executable regular file), optional TESSERA_COMMIT (version label; otherwise binary sha256).
# PARITY_READY_TIMEOUT_S (default 1200) bounds Tessera's `init -y .` run (the index verb);
# PARITY_CALL_TIMEOUT_S (default 120) bounds each other Tessera call; PARITY_STOP_TIMEOUT_S (default 20) bounds its whole
# stop verb, including daemon --stop. These bounds guard hangs, not fixed readiness waits.
#
# Exit codes: the verb's own (cli: the CLI's; call: 0 answered, 1 answered with an error, 2 no answer);
# 2 for a usage error; 3 when the tool is not built (Tessera requires TESSERA_BIN for every verb but db-name and
# index-folder); 4 for skipped work (last stderr line is `<side>: skipped: <reason>`, with empty stdout).
set -u
here=$(cd "$(dirname "$0")" && pwd)
case "${1:-}" in
  fork) shift; exec sh "$here/fork.sh" "$@" ;;
  tessera)
    shift
    # Tessera's server reads the idle timeout under its PROJECT_IDLE_ENV name
    # (crates/cli-support/src/serve_env_from_process.rs).
    [ -n "${PARITY_IDLE_MS:-}" ] && export CCTING_PROJECT_IDLE_TIMEOUT_MS="$PARITY_IDLE_MS"
    [ -n "${PARITY_COLD_BUILD_DELAY_MS:-}" ] && export CCTING_BUILDER_COLD_BUILD_DELAY_MS="$PARITY_COLD_BUILD_DELAY_MS"
    # The scenario gate answers jobs and open-dbs and skips what Tessera does not serve; it hands the rest on.
    case "${1:-}" in
      jobs|open-dbs|call) exec sh "$here/tessera_gate.sh" "$@" ;;
      *) exec sh "$here/tessera.sh" "$@" ;;
    esac ;;
  *) echo "usage: tool/tool.sh <fork|tessera> <verb> [args...]" >&2; exit 2 ;;
esac
