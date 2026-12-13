//! The diagnostic's totals and session history, separate from its file table.
use crate::diagnostic_range_label;
use crate::diagnostic_value_float as num;
use crate::diagnostic_value_integer as n;
use crate::diagnostic_value_text as s;
use serde_json::Value;
use tool_explore_decimal::js_fixed;
use tool_explore_decimal::FixedPrecision::*;
pub(super) fn render_diagnostic_header(r: &Value) -> Vec<String> {
    let (b, e, a, sel) = (&r["budget"], &r["envelope"], &r["allocation"], &r["selection"]);
    let mut out = vec![
        String::new(),
        format!("Ting explore diagnostic — \"{}\"", s(&r["query"])),
        format!("  project {} · {} files indexed", s(&r["projectRoot"]), n(&r["indexedFileCount"])),
    ];
    if let Some(note) = r["note"].as_str() {
        out.push(format!("  note: {note}"));
    }
    if let Some(session) = r.get("session") {
        let calls = n(&session["priorCalls"]);
        out.push(format!(
            "  session call #{} for this project · {} prior call{} · {} chars already served",
            session["callIndex"].as_u64().unwrap_or(0).to_string(),
            calls,
            if calls == "1" { "" } else { "s" },
            n(&session["priorResponseChars"])
        ));
        if let Some(files) = session["priorFiles"].as_array() {
            for f in files.iter().take(12) {
                let ranges = f["ranges"].as_array().map(Vec::as_slice).unwrap_or(&[]);
                let spans = ranges.iter().take(6).map(diagnostic_range_label).collect::<Vec<_>>().join(",");
                out.push(format!(
                    "    already served {} · {} chars · L{}{}",
                    s(&f["path"]),
                    n(&f["bytes"]),
                    spans,
                    if ranges.len() > 6 { format!(",+{}", ranges.len() - 6) } else { String::new() }
                ));
            }
            if files.len() > 12 {
                out.push(format!("    … +{} more already-served file(s)", files.len() - 12));
            }
        }
    }
    out.push(format!(
        "  envelope {} chars delivered · {} allocated of {} budget (hard ceiling {}){}{}",
        n(&e["chars"]),
        n(&e["allocatedChars"]),
        n(&b["maxOutputChars"]),
        n(&b["hardCeiling"]),
        if e["overBudget"] == true { " [over budget]" } else { "" },
        if e["truncated"] == true { " [TRUNCATED]" } else { "" }
    ));
    out.push(format!(
        "  source {} ({}%) · meta {} ({}%) · per-file cap {}",
        n(&e["sourceChars"]),
        js_fixed(num(&e["sourceShare"]) * 100.0, One),
        n(&e["metaChars"]),
        js_fixed(num(&e["metaShare"]) * 100.0, One),
        n(&b["maxCharsPerFile"])
    ));
    out.push(format!("  files {} grouped → {} past low-value filter → {} past score floor (>={}) → {} past relevance gate → {} in output (maxFiles {})",n(&sel["filesGrouped"]),n(&sel["filesPastLowValueFilter"]),n(&sel["filesPastScoreFloor"]),js_fixed(num(&sel["scoreFloor"]), One),n(&sel["filesRanked"]),n(&sel["filesInFinalOutput"]),n(&b["maxFiles"])));
    out.push(format!(
        "  relevance gate {} at graph >= {} (6% of max {})",
        if sel["graphGateApplied"] == true { "applied" } else { "not applied" },
        js_fixed(num(&sel["graphGateThreshold"]), Five),
        js_fixed(num(&sel["maxGraph"]), Five)
    ));
    let d = &r["dedup"];
    if num(&d["savedChars"]) > 0.0 {
        let names = d["backReferenced"]
            .as_array()
            .map(|a| a.iter().map(s).collect::<Vec<_>>().join(", "))
            .unwrap_or_default();
        out.push(format!(
            "  dedup {} chars not re-sent · {} file(s) fully back-referenced (each also freed a maxFiles slot){}",
            n(&d["savedChars"]),
            d["fullyBackReferenced"].as_array().map_or(0, Vec::len),
            if names.is_empty() { String::new() } else { format!(": {names}") }
        ));
    }
    let cliffed = a["cliffed"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    out.push(format!(
        "  allocation {} reserved of {} pool · cliff at weight {}{}",
        n(&a["reserved"]),
        n(&a["pool"]),
        js_fixed(num(&a["cliffAt"]), Two),
        if cliffed.is_empty() {
            " · nothing cliffed".into()
        } else {
            format!(
                " · {} cliffed to pointers: {}",
                cliffed.len(),
                cliffed.iter().map(s).collect::<Vec<_>>().join(", ")
            )
        }
    ));
    out.push(String::new());
    out
}
