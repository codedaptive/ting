//! Search JSON: one object of the tools-owned results array and the answer's state members, with truncation
//! diagnostics on the separate error stream (SPEC-ting-server rules 53 and 56).

use cli_nav_support::js_number_text;
use ::search::search::rank::search_results_json;
use ::search::search::rank::SearchResult;
use serde_json::{Map, Value};
use std::io::{self, Write};

/// Prints the two-space-indented object of `results` (`search_results_json`'s array, entries unchanged) and then
/// `members`, in their order, and reports a cut without mixing diagnostics into it. The object is built as text, since
/// `search_results_json` returns the array as text, which is placed into the object indented.
pub(crate) fn print_query_json(
    results: &[SearchResult],
    members: Map<String, Value>,
    truncated: bool,
    limit: f64,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<()> {
    let mut object = format!("{{\n  \"results\": {}", search_results_json(results).replace('\n', "\n  "));
    for (key, value) in members {
        let pretty = serde_json::to_string_pretty(&value).map_err(io::Error::other)?;
        object.push_str(&format!(",\n  {}: {}", Value::String(key), pretty.replace('\n', "\n  ")));
    }
    writeln!(out, "{object}\n}}")?;
    if truncated {
        writeln!(
            err,
            "Results truncated at {}; pass --limit to widen.",
            js_number_text(limit)
        )?;
    }
    Ok(())
}
