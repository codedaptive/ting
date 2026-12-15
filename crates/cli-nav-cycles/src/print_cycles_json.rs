//! The `cycles --json` report (fork 4fdda779 src/bin/codegraph.ts:3176), with its completeness and
//! index state (SPEC-ting-server rules 53 and 56).

use ::graph_data::LayerState;
use tool_support_completeness::{completeness_json, Completeness};
use tool_support_state::index_state_json;
use serde::Serialize;
use serde_json::Value;
use std::io::{self, Write};

/// `{ count, cycles, completeness, indexState, staleFiles }`, in that key order; `completeness` only
/// when given, `staleFiles` only when any.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CyclesReport<'a> {
    count: usize,
    cycles: &'a [Vec<String>],
    #[serde(skip_serializing_if = "Option::is_none")]
    completeness: Option<Value>,
    index_state: Value,
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    stale_files: &'a [String],
}

/// Prints the fork's `JSON.stringify({ count, cycles }, null, 2)`, every file of every group, with
/// `completeness` (`completeness_json`, when given), `indexState` (`states`) and `staleFiles`
/// (`stale`) appended, and a newline.
pub(super) fn print_cycles_json(
    cycles: &[Vec<String>],
    completeness: Option<&Completeness>,
    states: &[LayerState],
    stale: &[String],
    out: &mut dyn Write,
) -> io::Result<()> {
    let report = CyclesReport {
        count: cycles.len(),
        cycles,
        completeness: completeness.map(completeness_json),
        index_state: index_state_json(states),
        stale_files: stale,
    };
    serde_json::to_writer_pretty(&mut *out, &report).map_err(io::Error::other)?;
    writeln!(out)
}
