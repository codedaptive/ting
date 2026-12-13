//! Fill the reference's CLI-only gaps from the fork's CLI goldens, so rows the fork answers only through its CLI are
//! still compared with Tessera's answers, CLI to CLI.
//!
//! A key the right set answers, the left set (the fork's MCP goldens) lacks and the CLI set has is filled only when
//! the left set skips that key, or its tool is a CLI-only tool (`cli_only_tools`, from `cli_only.tsv`). Any other
//! missing left answer stays missing, so the comparison still reports a fork MCP answer that should exist, MCP to MCP;
//! an existing left answer is never replaced. The added keys are returned sorted.
use std::collections::BTreeMap;

use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::cli_only_tools::cli_only_tools;

pub fn cli_reference(
    left: &mut AnswerSet,
    left_skips: &BTreeMap<AnswerKey, String>,
    right: &AnswerSet,
    cli: &AnswerSet,
) -> Vec<AnswerKey> {
    let cli_only = cli_only_tools();
    let mut added = Vec::new();
    for key in right.keys() {
        let eligible = left_skips.contains_key(key) || cli_only.contains(&key.tool);
        if left.contains_key(key) || !eligible {
            continue;
        }
        if let Some(text) = cli.get(key) {
            left.insert(key.clone(), text.clone());
            added.push(key.clone());
        }
    }
    added
}
