use super::log_message::log_message;
use super::render_layer_build::render_layer_build;
use ::cli_support::Glyphs;
use ::server_core::protocol::{LayerState, QueuePlace};
use ::tool_support::completeness::{Completeness, ReasonKind, completeness_json, completeness_line, reason_details};
use serde_json::json;
use std::io::{self, Write};
use std::path::Path;

pub(super) fn render_pending_index(
    root: &Path,
    index_path: &Path,
    layer: Option<(&LayerState, Option<&QueuePlace>)>,
    json: bool,
    g: &Glyphs,
    out: &mut Vec<u8>,
) -> io::Result<()> {
    let c = &g.colors;
    let older = matches!(layer, Some((LayerState::OlderFormat, _)));
    let queued = match layer {
        Some((LayerState::OlderFormat, Some(QueuePlace::Queued { jobs_ahead, .. }))) => Some(jobs_ahead),
        _ => None,
    };
    if json {
        let mut report = json!({
            "initialized": true,
            "version": env!("CARGO_PKG_VERSION"),
            "projectPath": root.display().to_string(),
            "indexPath": index_path.display().to_string(),
        });
        if older {
            report["indexJob"] = json!("olderFormat");
            if let Some(n) = queued {
                report["queuePlace"] = json!(n);
            }
        }
        if layer.is_none() {
            report["indexJob"] = json!("rebuildingOrRemoving");
            report["completeness"] = completeness_json(&incomplete_index());
        }
        writeln!(out, "{report}")?;
    } else {
        writeln!(out, "\n{}\n", c.paint(c.bold, "Ting Status"))?;
        writeln!(out, "{} {}", c.paint(c.cyan, "Project:"), root.display())?;
        if let Some(n) = queued {
            return log_message(out, g, c.yellow, g.warn, &format!("older format: rebuild queued, place {n}"));
        }
        if older {
            return log_message(out, g, c.yellow, g.warn, "older format: rebuilt on the next open");
        }
        if layer.is_none() {
            log_message(out, g, c.yellow, g.warn,
                "Index is being rebuilt or removed: incomplete-index until that job finishes")?;
            return log_message(out, g, c.yellow, g.warn, &completeness_line(&incomplete_index()));
        }
    }
    if let Some((state, place)) = layer {
        render_layer_build(state, place, json, g, out)?;
    }
    Ok(())
}

fn incomplete_index() -> Completeness {
    let mut completeness = Completeness::default();
    completeness.add(reason_details(ReasonKind::IncompleteIndex, 1, &[]));
    completeness
}
