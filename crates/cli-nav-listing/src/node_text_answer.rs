//! `node` without `--json`: the node answer, asked of the machine server (server spec rule 39).
//! Owed no unit test (every path past the arguments needs a real server); the integration tests in
//! crates/tessera/tests/cli/routed_tool_commands.rs and partial_answer_sign.rs run it through the built binary.

use cli_nav_support::{nav_error, not_initialized_text, warn_rebuild_in_progress, NavArgs};
use super::node_args::{node_args, node_offset};
use super::node_wire_offset::node_wire_offset;
use cli_support_requests::ask_server_tool;
use cli_support_requests::{cli_data_folder, write_partial_index_sign};
use server_host_exchange::ControlFailure;
use cli_support_terminal::Glyphs;
use ::tool_support_folder::PARTIAL_INDEX_SIGN;
use std::io::Write;
use std::path::Path;

/// Sends `node` with `node_args` and the `--offset` number as `node_wire_offset` sends it, through
/// `ask_server_tool` with `start` and no `projectPath` (the server answers from the nearest initialized index at
/// or above `start`, which is also the call's `projectPath`); prints `warn_rebuild_in_progress`'s warning for the
/// root the reply names on stderr while another process rebuilds that finished index in the CLI's data folder
/// (`cli_data_folder`, the one `ask_server_tool` names to the server), then the answer's first text (for a
/// +Infinity offset, its past-the-end sentence saying `offset Infinity`) and a newline, then, when the answer is not
/// an error and carries the server's sign item (a partial folder's), `PARTIAL_INDEX_SIGN` after a blank line.
/// Returns 1 for a tool error, or after `Node lookup failed: <why>` on stderr when the server cannot be named,
/// reached or asked, cannot open the index, or a write (the warning's included) fails, or after the
/// not-initialized line naming `start` when the server finds no initialized index at or above it (during a first build, the building note and 0); else 0.
pub(crate) fn node_text_answer(
    server: &cli_support_requests::Server,
    options: &NavArgs,
    start: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let mut arguments = node_args(options);
    // JSON has no Infinity: node_wire_offset sends a finite stand-in and names the past-the-end text to put back.
    let (offset, restore) = node_wire_offset(node_offset(options));
    if let Some(offset) = offset {
        arguments.insert("offset".to_string(), offset);
    }
    let (reply, root) = match ask_server_tool(server, &|name| std::env::var(name).ok(), "node", arguments, start, err) {
        Ok(answered) => answered,
        Err(ControlFailure::NotInitialized) => return nav_error(glyphs, err, &not_initialized_text("node", start)),
        Err(ControlFailure::Failed(why)) => return nav_error(glyphs, err, &format!("Node lookup failed: {why}")),
    };
    if let Err(error) = warn_rebuild_in_progress((server.rebuilding)(&root, cli_data_folder(&|name| std::env::var(name).ok()).as_deref()), glyphs, err) {
        return nav_error(glyphs, err, &format!("Node lookup failed: {error}"));
    }
    let first = reply.content.first().map_or("", |item| item.text.as_str());
    let text = match &restore {
        Some((from, to)) => format!("{}\n", first.replacen(from.as_str(), to, 1)),
        None => format!("{first}\n"),
    };
    let signed = !reply.is_error && reply.content.iter().skip(1).any(|item| item.text == PARTIAL_INDEX_SIGN);
    let written = out.write_all(text.as_bytes()).and_then(|()| {
        if signed { write_partial_index_sign(&text, false, out, err) } else { Ok(()) }
    });
    match written {
        Ok(()) => i32::from(reply.is_error),
        Err(error) => nav_error(glyphs, err, &format!("Node lookup failed: {error}")),
    }
}
