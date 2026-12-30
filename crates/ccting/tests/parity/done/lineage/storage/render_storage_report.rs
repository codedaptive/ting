use crate::done::lineage::LineageRun;

use super::{storage_expected_steps, storage_totals, StorageKind, StorageStep};

type Row<'a> = (String, Option<&'a StorageStep>);

pub fn render_storage_report(layout: &str, runs: &[(&LineageRun, &[StorageStep])]) -> String {
    let mut text = String::new();
    for &(run, steps) in runs.iter().filter(|(run, _)| run.fact("layout") == layout) {
        text.push_str(&format!("\n## Storage: {}\n\n", run.name));
        text.push_str("Logical file sizes in bytes, not disk use.\n\n");
        let rows: Vec<_> = storage_expected_steps(layout, run.fact("shape_levels").parse().unwrap_or(0))
            .into_iter()
            .map(|label| {
                let step = steps.iter().find(|step| step.step.split_once('-').is_some_and(|(_, name)| name == label));
                (label, step)
            })
            .collect();
        render_sizes(&mut text, &rows);
        render_pins(&mut text, &rows);
        for step in steps {
            render_files(&mut text, step);
        }
    }
    text
}

fn render_sizes(text: &mut String, rows: &[Row<'_>]) {
    text.push_str("| step | graph | generation | search | other | total | change | peak |\n");
    text.push_str("|---|---|---|---|---|---|---|---|\n");
    let mut stages = String::new();
    let mut previous = Some(0);
    for (label, step) in rows {
        let (total, delta) = render_row(text, label, *step, previous);
        match label.as_str() {
            "first-checkout" => stages.push_str(&format!("\n- first checkout: {}\n", observed(total))),
            name if name.starts_with("checkout-") => stages.push_str(&format!(
                "- successive checkout sharing a parent ({name}): {}\n", observed(delta)
            )),
            "edit" => stages.push_str(&format!("- one small edit: {}\n", observed(delta))),
            "pre-removed" if rows.iter().all(|(name, _)| name != "edit") => {
                stages.push_str("- one small edit: unknown\n");
            }
            "removed" => stages.push_str(&format!(
                "- freed at once after one folder is removed: {}\n\
                 - freed after leases and retention: unknown (not observed)\n",
                observed(delta.map(|n| -n))
            )),
            _ => {}
        }
        previous = total;
    }
    text.push_str(&stages);
}

fn render_row(
    text: &mut String,
    label: &str,
    step: Option<&StorageStep>,
    parent: Option<i128>,
) -> (Option<i128>, Option<i128>) {
    let Some(step) = step else {
        text.push_str(&format!("| {label} | unknown | unknown | unknown | unknown | unknown | unknown | unknown |\n"));
        return (None, None);
    };
    let sizes = storage_totals(step);
    let [graph, generation, search, other] = sizes;
    let total: i128 = sizes.into_iter().map(i128::from).sum();
    let (delta, change) = match (label, parent) {
        ("pre-removed", _) => (None, "-".into()),
        (_, Some(before)) => {
            let change = total - before;
            (Some(change), format!("{change:+}"))
        }
        (_, None) => (None, "unknown".into()),
    };
    let peak = step.peak.map_or_else(|| "unknown".into(), |n| n.to_string());
    text.push_str(&format!(
        "| {} | {graph} | {generation} | {search} | {other} | {total} | {change} | {peak} |\n",
        step.step
    ));
    (Some(total), delta)
}

fn observed(bytes: Option<i128>) -> String {
    bytes.map_or_else(|| "unknown".into(), |n| format!("{n} B"))
}

fn render_pins(text: &mut String, rows: &[Row<'_>]) {
    text.push_str("\n| graph | pinned by |\n|---|---|\n");
    let before = rows.iter().take_while(|(label, _)| label != "pre-removed");
    let Some(step) = before.filter_map(|(_, step)| *step).filter(|step| !step.pins.is_empty()).last() else {
        text.push_str("| unknown | unknown |\n");
        return;
    };
    for (id, folders) in &step.pins {
        text.push_str(&format!("| {id} | {} |\n", folders.join(", ")));
    }
}

fn render_files(text: &mut String, step: &StorageStep) {
    text.push_str(&format!("\n### {}\n", step.step));
    for area in &step.unread {
        text.push_str(&format!("\n- status unknown for {area}"));
    }
    if !step.unread.is_empty() {
        text.push('\n');
    }
    text.push_str("\n| file | kind | bytes |\n|---|---|---|\n");
    for file in &step.files {
        let kind = match file.kind {
            StorageKind::Graph => "graph",
            StorageKind::Generation => "generation",
            StorageKind::Search => "search",
            StorageKind::Other => "other",
        };
        let bytes = file.bytes.map_or_else(|| "absent".into(), |n| n.to_string());
        text.push_str(&format!("| {}/{} | {kind} | {bytes} |\n", file.area, file.name));
    }
}
