//! CLI requests, index selection and command answers.

use crate::{FreshSync, Projects};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// One CLI-only command (server spec rule 39, third bullet): the server computes its whole output and exit code,
/// with the command's own renderers, and the CLI prints them. Registered in the `ToolRegistry` by name
/// (`register_cli_command`); never an MCP tool, never in `tools/list`. `Send + Sync` because a session is served
/// on whichever thread reads its client.
pub trait CliCommand: Send + Sync {
    /// The command's output and exit code for `call`. A failure the command reports is an answer too: its text on
    /// `stderr` and its exit code.
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer;

    /// True for a command that picks its own index from the request, as `prompt-hook`'s front-load plan does (server
    /// spec rule 39: each command answers from the index it picks today). The server then skips its own root pick and
    /// answers no `NOT_INITIALIZED`; the root is `own_index_root`'s.
    fn picks_its_own_index(&self) -> bool {
        false
    }

    /// For a command that picks its own index, the root it picks for `request`, or `None` when it picks none. The
    /// server treats a picked root as a root it picked itself (rule 39): the call's `index_root`, and held by the
    /// builder in the request's data folder there, under that root's repository anchor;
    /// with none, nothing is held and `index_root` is the request's `start`. Not asked of a command that does not
    /// pick its own index.
    fn own_index_root(&self, _request: &CliCommandRequest) -> Option<PathBuf> {
        None
    }
}

/// One `ccting/cliCommand` request as the server hands it to its command: the request, the index root the
/// server picked for it, the server's open-project table to open that root from, and the session's fresh-sync
/// handle for a command that syncs before it answers (`checkpoint --fresh`), `None` when the server has no builder.
pub struct CliCommandCall<'a> {
    pub request: &'a CliCommandRequest,
    /// The root of the initialized index the server picked from the request's `start`; for a command that picks its
    /// own index (`picks_its_own_index`), the root it picked (`own_index_root`), else the request's `start` itself.
    pub index_root: PathBuf,
    pub projects: Arc<dyn Projects>,
    pub fresh_sync: Option<Arc<dyn FreshSync>>,
}

/// Whether a CLI command's start path is outside what its index root covers, for the commands that check it
/// (`blast`, `orphans`: a nested repository with no index of its own). The server asks it on every
/// `ccting/cliToolCall` once the index root is known to be initialized; `true` is answered as not initialized.
pub trait CliIndexGate: Send + Sync {
    /// True when `start` is not covered by the index at `index_root` for the tool `tool`, that index opened in the
    /// data folder the request names (`folder`, its raw `CCTING_DIR`; None when unset).
    fn uncovered(
        &self,
        tool: &str,
        start: &Path,
        index_root: &Path,
        folder: Option<&str>,
        projects: &dyn Projects,
    ) -> bool;
}

/// One CLI-only command for the server to answer (server spec rule 39, third bullet): the command's name and
/// words after it, the directory it was launched in, the path the server's index walk starts at, the data folder
/// the CLI names (its `CCTING_DIR`), and what the command needs of its terminal and process to render as it
/// would in the CLI. The CLI picks no index: the server picks it from `start`, in the request's folder.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CliCommandRequest {
    /// The command's name as typed (`callers`, `checkpoint`), the key a `CliCommand` is registered under.
    pub command: String,
    /// The words after the command name.
    pub args: Vec<String>,
    /// The absolute directory the command was launched in.
    pub launch_dir: PathBuf,
    /// The absolute path the command's index walk starts at: its path operand resolved against `launch_dir`,
    /// else `launch_dir`.
    pub start: PathBuf,
    /// True when `start` names the index root itself, with no upward walk (grep's `-p`).
    #[serde(default)]
    pub start_is_root: bool,
    /// The CLI's raw `CCTING_DIR`, None when unset: the server picks and opens the command's index in this folder
    /// (server spec rule 39); prompt-hook's probes, opens and rebuild-lock reads use it too. Left out of the wire form
    /// when None.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    /// The glyph set the CLI process picked for its terminal, in the form the CLI side serializes it.
    #[serde(default)]
    pub glyphs: serde_json::Value,
    /// The environment variables the command reads, by name.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// The command's standard input, for a command that reads it.
    #[serde(default)]
    pub stdin: Option<String>,
}

/// What a CLI-only command prints and how it exits, computed by the server: the CLI writes `stdout` and `stderr`
/// as they are and exits with `exit_code`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CliCommandAnswer {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}
