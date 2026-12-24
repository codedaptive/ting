use super::super::support::{nav_error, not_initialized_text, warn_rebuild_in_progress, NavArgs};
use super::{node_args, node_offset, node_wire_offset};
use ::cli_support::{ask_server_tool, write_lineage_guidance, write_partial_index_sign, CalledTool, ControlFailure, Glyphs};
use ::tool_support::folder::PARTIAL_INDEX_SIGN;
use std::io::Write;
use std::path::Path;

pub(crate) fn node_text_answer(
    options: &NavArgs,
    start: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let mut arguments = node_args(options);
    let (offset, restore) = node_wire_offset(node_offset(options));
    if let Some(offset) = offset {
        arguments.insert("offset".to_string(), offset);
    }
    let CalledTool { result: reply, rebuild_in_progress, .. } = match ask_server_tool(&|name| std::env::var(name).ok(), "node", arguments, start, err) {
        Ok(CalledTool { guidance: Some(text), .. }) => return write_lineage_guidance(&text, false, out).unwrap_or(1),
        Ok(answered) => answered,
        Err(ControlFailure::NotInitialized) => return nav_error(glyphs, err, &not_initialized_text("node", start)),
        Err(ControlFailure::Failed(why)) => return nav_error(glyphs, err, &format!("Node lookup failed: {why}")),
    };
    if let Err(error) = warn_rebuild_in_progress(rebuild_in_progress, glyphs, err) {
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
