use super::log_message::log_message;
use ::cli_support::Glyphs;
use ::server_core::protocol::QueuePlace;
use serde_json::{Value, json};
use std::io::{self, Write};

pub(super) fn render_index_sync(
    place: &QueuePlace,
    json: bool,
    g: &Glyphs,
    out: &mut Vec<u8>,
) -> io::Result<()> {
    let (state, text) = match place {
        QueuePlace::Queued { jobs_ahead, .. } => (
            json!({"state":"queued", "queuePlace":jobs_ahead}),
            format!("Index sync: queued, {jobs_ahead} {} ahead", if *jobs_ahead == 1 { "job" } else { "jobs" }),
        ),
        QueuePlace::Running => (json!({"state":"running"}), "Index sync: running".into()),
        QueuePlace::NotQueued | QueuePlace::OlderFormat => return Ok(()),
    };
    if json {
        let mut report: Value = serde_json::from_slice(out)?;
        report["indexSync"] = state;
        out.clear();
        return writeln!(out, "{report}");
    }
    log_message(out, g, g.colors.blue, g.info, &text)
}
