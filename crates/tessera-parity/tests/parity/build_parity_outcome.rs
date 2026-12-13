//! Assemble a parity outcome with known-difference classification (answer patterns, then json-key rows; ADR 0001), both skip lists, the core-answer verdict
//! and unresolved tags. Its CLI key list starts empty; `compare_answer_dirs` fills it when the reference was completed
//! from the fork's CLI goldens. Its better list starts empty: split_better needs the correctness facts, which the step
//! that has them applies.
use std::collections::BTreeMap;

use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::compare_answer_sets::compare_answer_sets;
use crate::k28_tag::k28_tag;
use crate::known_difference::KnownDifference;
use crate::parity_outcome::ParityOutcome;
use crate::skipped_absent::skipped_absent;
use crate::split_core::split_core;
use crate::split_json_key::split_json_key;
use crate::split_known::split_known;
use crate::split_left_skipped::split_left_skipped;
use crate::split_skipped::split_skipped;

pub fn build_parity_outcome(
    left: AnswerSet,
    right: AnswerSet,
    known: &[KnownDifference],
    language: &str,
    left_skips: &BTreeMap<AnswerKey, String>,
    right_skips: &BTreeMap<AnswerKey, String>,
) -> ParityOutcome {
    let (diffs, mut excused) = split_known(compare_answer_sets(&left, &right), known, language);
    let (diffs, json_keyed) = split_json_key(diffs, known, &left, &right);
    excused.extend(json_keyed);
    let (diffs, mut skipped) = split_skipped(diffs, right_skips);
    let (diffs, left_skipped) = split_left_skipped(diffs, left_skips);
    skipped.extend(left_skipped);
    skipped.extend(skipped_absent(&left, &right, left_skips, right_skips));
    let (diffs, reported) = split_core(diffs, &left, &right);
    let differences = diffs.into_iter().map(|diff| {
        let tag = k28_tag(&diff, &left, &right);
        (diff, tag)
    }).collect();
    ParityOutcome { left, right, differences, known: excused, better: Vec::new(), reported, cli: Vec::new(), skipped }
}
