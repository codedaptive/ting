//! The server lane's tests that run the built binary or read the real process table (rule 11: validation; the three procargs2 tests of `stop_servers_tests` run neither). `top_level_usage` and `version_binary`
//! run it with no command and with each version spelling; `index_commands` runs the index and maintenance commands;
//! `worktree_hook` runs the binary's `worktree-hook` command; `server_process` runs `serve --mcp` as hosts do, with
//! the machine server; `botlink` runs the binary's `botlink` operations against a machine server; `nav` runs the
//! binary's `node`, `files`, `callers`, `callees`, `impact` and `query` commands, and `status_json` its `status -j`.
//! `stop_servers` cleans up discoverable detached servers.

mod botlink;
pub(crate) mod bounded_output;
#[cfg(unix)]
mod bounded_output_tests;
mod index_commands;
mod nav;
mod server_process;
mod status_json;
#[cfg(unix)]
mod stop_servers;
#[cfg(unix)]
mod stop_servers_tests;
mod top_level_usage;
mod version_binary;
mod worktree_hook;
