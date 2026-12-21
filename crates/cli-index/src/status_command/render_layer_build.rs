use super::log_message::log_message;
use ::cli_support::Glyphs;
use ::server_core::protocol::{LayerState, QueuePlace};
use serde_json::{Value, json};
use std::io::{self, Write};

pub(super) fn render_layer_build(
    state: &LayerState,
    place: Option<&QueuePlace>,
    json: bool,
    g: &Glyphs,
    out: &mut Vec<u8>,
) -> io::Result<()> {
    let (word, text) = match state {
        LayerState::Queued => ("queued", "queued"),
        LayerState::Waiting { .. } => ("waiting", "waiting"),
        LayerState::Running => ("running", "building"),
        LayerState::Failed { .. } => ("failed", "failed"),
        LayerState::Built => ("built", "built"),
        LayerState::OlderFormat => return Ok(()),
    };
    let ahead = match (state, place) {
        (LayerState::Queued, Some(QueuePlace::Queued { jobs_ahead, .. })) => Some(jobs_ahead),
        _ => None,
    };
    if json {
        let mut report: Value = serde_json::from_slice(out)?;
        report["layerBuild"] = json!({"state": word});
        if let LayerState::Waiting { message } | LayerState::Failed { message } = state {
            report["layerBuild"]["message"] = json!(message);
        }
        if let Some(n) = ahead {
            report["layerBuild"]["queuePlace"] = json!(n);
        }
        out.clear();
        return writeln!(out, "{report}");
    }
    if let LayerState::Waiting { message } = state {
        return log_message(out, g, g.colors.blue, g.info, &format!("Layer build: {text}: {message}"));
    }
    if let LayerState::Failed { message } = state {
        return log_message(out, g, g.colors.red, g.err, &format!("Layer build: {text}: {message}"));
    }
    if let Some(n) = ahead {
        return log_message(out, g, g.colors.blue, g.info, &format!("Layer build: queued, {n} {} ahead", if *n == 1 { "job" } else { "jobs" }));
    }
    log_message(out, g, g.colors.blue, g.info, &format!("Layer build: {text}"))
}
