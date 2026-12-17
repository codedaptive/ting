//! Test-only ArkTS extraction and lookups, through the one walker the crate plugs into: its pure walk, with a fixed
//! `updated_at` and the value-refs switch on, so no test reads the clock or the environment. The tests' expected
//! values are written from fork 4fdda779's code (arkts.ts and extractCall's ArkTS branch); the fork's own output is
//! compared in crates/extract-golden/tests/extract (arkts_calls, arkts_golden).

use ::extract_base::tree_sitter::extract_tree_sitter_with;
use ::extract_base_context::ExtractCancel;
use ::shared_model::{EdgeKind, ExtractionResult, NodeKind, ReferenceKind};
use extract_arkts::arkts::ArktsExtractor;

fn run(source: &str) -> ExtractionResult {
    extract_tree_sitter_with(
        "entry/src/main/ets/pages/Index.ets",
        source,
        &ArktsExtractor::default(),
        &ExtractCancel::new(),
        1_700_000_000_123,
        true,
        None,
    )
    .expect("an uncancelled walk returns a result")
}

/// Every reference of `kind` as (name, line, column, the name of the node it is from).
fn refs(result: &ExtractionResult, kind: EdgeKind) -> Vec<(String, u32, u32, String)> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| {
            let from = result.nodes.iter().find(|n| n.id == r.from_node_id).map_or(String::new(), |n| n.name.clone());
            (r.reference_name.clone(), r.line, r.column, from)
        })
        .collect()
}

/// The calls `source` makes, as `refs` gives them.
fn calls(source: &str) -> Vec<(String, u32, u32, String)> {
    refs(&run(source), EdgeKind::Calls)
}

fn call(name: &str, line: u32, column: u32, from: &str) -> (String, u32, u32, String) {
    (name.to_string(), line, column, from.to_string())
}

/// The decorators of the node named `name`.
fn decorators(result: &ExtractionResult, name: &str) -> Option<Vec<String>> {
    result
        .nodes
        .iter()
        .find(|n| n.name == name)
        .unwrap_or_else(|| panic!("missing {name}: {:?}", result.nodes))
        .decorators
        .clone()
}

mod cases;
