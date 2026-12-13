//! Revalidation through the real exported process_snapshot entry with mocked OS calls, budget and clock, not physical
//! process-exit proof. A nonempty row rejected by ROW gets the shared single retry; live identity needs two fresh,
//! coherent observations. Gone requires a zombie or liveness proof, including the extra native-shaped ESRCH probe allowed only
//! for an explicitly owned post-signal target's branded final row failure. Empty, whitespace-only, nonzero and
//! liveness-error paths get no new fallback. Darwin-shaped rows restrict this module to macOS.
//! Call notation: B is a budget check, B2000 the ps cap check, X a mocked ps invocation, K a mocked liveness probe.
#[path = "snapshot_reval_run.rs"]
mod snapshot_reval_run;

use snapshot_reval_run::{run_case, RevalRun, SECRET};


#[path = "revalidation_rows.rs"]
mod rows;

use rows::{Fact, ROWS};

/// Check all observations for a fixture on the same run. A second invocation
/// could otherwise print a good probe outcome for a different sequence.
fn revalidate() {
    crate::cases::check(4, ROWS.iter().map(|&(id, row)| (id, (id, row))), |(id, row)| {
        let (result, exec, alive, sequence, facts) = row;
        let run = run_case(id);
        assert_result(&run, result);
        assert_calls(&run, sequence, exec, alive);
        assert_safe(&run);
        for fact in facts {
            match *fact {
                Fact::Fresh => assert_fresh_identity(&run),
                Fact::Original => assert_original_row_error(&run),
                Fact::Thrown(error, cause) => assert_thrown(&run, error, cause),
                Fact::Field(key, expected) => assert_eq!(run.get(key), Some(expected), "{key}"),
                Fact::Annotation(key, expected) => assert_annotation(&run, key, expected),
                Fact::Group(prefix, expected) => assert_group(&run, prefix, expected),
                Fact::Probe(expected) => assert_probe(&run, expected),
            }
        }
    });
}

case_table! { revalidate, }

#[path = "revalidation_checks.rs"]
mod checks;
use checks::*;
