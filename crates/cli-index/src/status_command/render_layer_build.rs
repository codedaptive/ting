use super::log_message::log_message;
use ::cli_support::Glyphs;
use ::server_core::protocol::LayerState;
use serde_json::{Value, json};
use std::io::{self, Write};

pub(super) fn render_layer_build(
    state: &LayerState,
    json: bool,
    g: &Glyphs,
    out: &mut Vec<u8>,
) -> io::Result<()> {
    let (word, text) = match state {
        LayerState::Queued => ("queued", "queued"),
        LayerState::Running => ("running", "building"),
        LayerState::Failed { .. } => ("failed", "failed"),
        LayerState::Built => ("built", "built"),
    };
    if json {
        let mut report: Value = serde_json::from_slice(out)?;
        report["layerBuild"] = json!({"state": word});
        if let LayerState::Failed { message } = state {
            report["layerBuild"]["message"] = json!(message);
        }
        out.clear();
        return writeln!(out, "{report}");
    }
    if let LayerState::Failed { message } = state {
        return log_message(out, g, g.colors.red, g.err, &format!("Layer build: {text}: {message}"));
    }
    log_message(out, g, g.colors.blue, g.info, &format!("Layer build: {text}"))
}
