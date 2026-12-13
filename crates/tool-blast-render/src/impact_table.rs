//! `impact_table`: the markdown report's table of affected areas.

use super::plural::plural;
use tool_blast_radius::{BlastReport, Module};
use std::collections::HashMap;

/// Table rows under the headline; the rest fold into one "smaller areas" row.
const MAX_TABLE_ROWS: usize = 6;

/// The fork's `impactTable` (render.ts:134-157): one row per affected module with the nearest symbol to start
/// reading at and the changed areas that reach it, up to MAX_TABLE_ROWS; the rest fold into one row naming the
/// first three.
pub(crate) fn impact_table(r: &BlastReport) -> Vec<String> {
    let mut area_of: HashMap<&str, &str> = HashMap::new();
    for a in &r.areas {
        for f in &a.files {
            area_of.insert(f, &a.label);
        }
    }
    let mut rows = vec![
        "| Can be affected | Symbols | Nearest hop | Reached from |".to_string(),
        "| --- | --: | --- | --- |".to_string(),
    ];
    let shown = r.modules.len().min(MAX_TABLE_ROWS);
    rows.extend(r.modules[..shown].iter().map(|m| row(m, &area_of)));
    let hidden = &r.modules[shown..];
    if !hidden.is_empty() {
        let symbols: usize = hidden.iter().map(|m| m.symbols.len()).sum();
        let names: Vec<&str> = hidden.iter().take(3).map(|m| m.label.as_str()).collect();
        let more = if hidden.len() > 3 { ", …" } else { "" };
        rows.push(format!(
            "| _{}_ | {symbols} | {}{more} | see below |",
            plural(hidden.len(), "smaller area"),
            names.join(", ")
        ));
    }
    rows
}

/// One module's row: its label, symbol count, nearest hop and the areas it is reached from.
fn row(m: &Module, area_of: &HashMap<&str, &str>) -> String {
    let hop = m.symbols.first().map_or_else(
        || "—".to_string(),
        |s| {
            let marked = if s.questionable { ", questionable" } else { "" };
            format!(
                "`{}:{}` {} — {}, depth {}{marked}",
                s.node.path, s.node.span, s.node.name, s.relation, s.depth
            )
        },
    );
    let mut names: Vec<&str> = Vec::new();
    for f in &m.from {
        let name = area_of.get(f.as_str()).copied().unwrap_or(f);
        if !names.contains(&name) {
            names.push(name);
        }
    }
    // Two names, then a count, so the column cannot outgrow the table.
    let from = match names.len() {
        0 => "—".to_string(),
        1 | 2 => names.join(", "),
        n => format!("{} +{}", names[..2].join(", "), n - 2),
    };
    format!("| {} | {} | {hop} | {from} |", m.label, m.symbols.len())
}
