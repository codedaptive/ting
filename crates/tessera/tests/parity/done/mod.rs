//! The "Done" checks, one folder per check: xiu (Done 11) runs against a fixture repository; overlay (Done 6,
//! the overlay index) and vcs (Done 9, one VCS library) each judge evidence their `bin/` script gathered into
//! assertions, rendered PASS or FAIL one per line. served (Done 7, every command asks the one server) judges each CLI
//! command, run plain and with the index denied, against SPEC-ting-server rule 39 into rule verdicts.
//! completeness (Done 13), uncertainty (Done 14) and freshness (Done 15) judge Tessera's raw answers against rules 45
//! to 56 into rule verdicts, each PASS, FAIL or NOT RUN. Those answers are never normalised first, because
//! output_text_strips.rs removes or rewrites what these checks assert: the completeness lines, state lines and marks,
//! rule 47's empty-answer wording and rule 49's JSON keys. cold_index (Done 4, the cold index) judges the run records
//! `bin/done-4.sh` writes into one PASS, FAIL or NOT RUN. Every check ends the same way (fail_judged): after its
//! verdict is written and printed, the step fails when any item was judged FAIL.
pub mod cold_index;
pub mod completeness;
pub mod freshness;
pub mod lineage;
pub mod overlay;
pub mod served;
pub mod uncertainty;
pub mod vcs;
pub(crate) mod xiu;

mod assertion;
mod exit_code;
mod fail_judged;
mod render_assertions;
mod render_verdicts;
mod rule_outcome;
mod rule_verdict;

pub use assertion::Assertion;
pub(crate) use exit_code::exit_code;
pub use fail_judged::fail_judged;
pub use render_assertions::render_assertions;
pub use render_verdicts::render_verdicts;
pub use rule_outcome::RuleOutcome;
pub use rule_verdict::RuleVerdict;
