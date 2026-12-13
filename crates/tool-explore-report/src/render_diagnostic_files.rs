//! Human rendering of allocation, delivery, dedup and skipped-file measurements.
use crate::diagnostic_value_float as num;
use crate::diagnostic_value_integer as n;
use crate::diagnostic_value_text as s;
use crate::{diagnostic_flags, diagnostic_range_label};
use serde_json::Value;
use tool_explore_decimal::js_fixed;
use tool_explore_decimal::FixedPrecision::*;
pub(super) fn render_diagnostic_files(files: &[Value]) -> Vec<String> {
    let mut out = Vec::new();
    let shown = files
        .iter()
        .filter(|f| num(&f["emittedChars"]) > 0.0 || num(&f["finalChars"]) > 0.0 || f["render"] == "backref")
        .collect::<Vec<_>>();
    if shown.is_empty() {
        out.push("  (no file source in the final output)".into());
    } else {
        out.push("   #  alloc%  deliv%    bytes  reserved  score    graph  hits  pen   flags                render     file".into());
        for f in shown {
            let render =
                format!("{}{}", f["render"].as_str().unwrap_or("-"), if f["clipped"] == true { "*" } else { "" });
            out.push(format!(
                "  {:>2}  {:>6}  {:>6}  {:>7}  {:>8}  {:>5}  {:>7}  {:>4}  {:>4}  {:<19}  {:<9}  {}",
                f["rank"].as_u64().unwrap_or(0).to_string(),
                format!("{}%", js_fixed(num(&f["allocatedShare"]) * 100.0, One)),
                format!("{}%", js_fixed(num(&f["share"]) * 100.0, One)),
                n(&f["emittedChars"]),
                if f["allowance"].is_null() { "-".into() } else { n(&f["allowance"]) },
                js_fixed(num(&f["score"]), One),
                js_fixed(num(&f["graphScore"]), Five),
                f["termHits"].as_u64().unwrap_or(0).to_string(),
                js_fixed(num(&f["penalty"]), Two),
                diagnostic_flags(f),
                render,
                s(&f["path"])
            ));
            out.push(format!("        kinds: {}", f["kinds"].as_str().filter(|s| !s.is_empty()).unwrap_or("-")));
            if !f["spendable"].is_null() && !f["allowance"].is_null() && f["spendable"] != f["allowance"] {
                out.push(format!("        spendable: {} (reservation + inherited slack)", n(&f["spendable"])));
            }
            if !f["funded"].is_null()
                && !f["spendable"].is_null()
                && num(&f["funded"]) < (num(&f["spendable"]) * 1.5).round()
            {
                out.push(format!(
                    "        funded: {} (held to this so the files below keep their reservations)",
                    n(&f["funded"])
                ));
            }
            if num(&f["dedupSavedChars"]) > 0.0 {
                let ranges = f["dedupCovered"].as_array().map(Vec::as_slice).unwrap_or(&[]);
                let spans = ranges.iter().take(6).map(diagnostic_range_label).collect::<Vec<_>>().join(",");
                out.push(format!(
                    "        dedup: {} chars already sent this session · L{}{}",
                    n(&f["dedupSavedChars"]),
                    spans,
                    if ranges.len() > 6 { format!(",+{}", ranges.len() - 6) } else { String::new() }
                ));
            }
        }
        out.push("  (bytes = source allocated by the render loop; deliv% = 0 means the hard ceiling dropped the section)".into());
        out.push("  (* = clipped: some source in this file was elided, windowed, or its section dropped)".into());
    }
    let skipped = files
        .iter()
        .filter(|f| num(&f["emittedChars"]) == 0.0 && num(&f["finalChars"]) == 0.0)
        .collect::<Vec<_>>();
    if !skipped.is_empty() {
        out.push(String::new());
        out.push("  ranked but never rendered:".into());
        for f in skipped.iter().take(15) {
            out.push(format!(
                "    #{:>2} {} — {} (score {}, graph {}, hits {}, pen {}, {}, {})",
                f["rank"].as_u64().unwrap_or(0).to_string(),
                s(&f["path"]),
                f["skipped"].as_str().or_else(|| f["render"].as_str()).unwrap_or("not reached"),
                js_fixed(num(&f["score"]), One),
                js_fixed(num(&f["graphScore"]), Five),
                f["termHits"].as_u64().unwrap_or(0).to_string(),
                js_fixed(num(&f["penalty"]), Two),
                diagnostic_flags(f),
                f["kinds"].as_str().filter(|s| !s.is_empty()).unwrap_or("-")
            ));
        }
        if skipped.len() > 15 {
            out.push(format!("    … and {} more", skipped.len() - 15));
        }
    }
    out
}
