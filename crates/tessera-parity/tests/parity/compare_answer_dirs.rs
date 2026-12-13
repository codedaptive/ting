//! Compare two answer directories with their skip lists and known differences.
//!
//! With `left_cli`, a third directory (the fork's CLI goldens) supplies the left answers for rows the right set
//! answers and the left set lacks that are a row the left set skips or a row of a CLI-only tool (`cli_only.tsv`)
//! (`cli_reference`); the outcome lists those keys in `cli`. Without it, `cli` is empty.
use std::path::Path;

use crate::build_parity_outcome::build_parity_outcome;
use crate::cli_reference::cli_reference;
use crate::known_difference::KnownDifference;
use crate::load_answer_set::load_answer_set;
use crate::parity_outcome::ParityOutcome;
use crate::skipped_from::skipped_from;

pub fn compare_answer_dirs(
    left: &Path,
    right: &Path,
    known: &[KnownDifference],
    language: &str,
    left_cli: Option<&Path>,
) -> Result<ParityOutcome, String> {
    let mut left_set = load_answer_set(left).map_err(|e| format!("{}: {e}", left.display()))?;
    let right_set = load_answer_set(right).map_err(|e| format!("{}: {e}", right.display()))?;
    let left_skips = skipped_from(left)?;
    let right_skips = skipped_from(right)?;
    let cli = match left_cli {
        Some(dir) => {
            let cli_set = load_answer_set(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            cli_reference(&mut left_set, &left_skips, &right_set, &cli_set)
        }
        None => Vec::new(),
    };
    let mut outcome = build_parity_outcome(left_set, right_set, known, language, &left_skips, &right_skips);
    outcome.cli = cli;
    Ok(outcome)
}
