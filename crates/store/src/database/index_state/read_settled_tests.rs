// codechi:test zit
//! `read_settled`: settled, moved and failed reads, over scripted stamps and reads.

use std::cell::Cell;

use super::layer_state::LayerState;
use super::read_settled::read_settled;
use super::state_read::StateRead;
use crate::database::base::store_error::StoreError;
use crate::database::index_state::index_completion::IndexCompletion;
use crate::database::layered::LayerId;

/// What a row expects: the value with the `writes` of the stamps it settled on, `Unsettled` with the last stamps'
/// `writes`, or the read's own error.
#[derive(Debug, PartialEq)]
enum Expect {
    Read(u32, u64),
    Unsettled(u64),
    Failed,
}

/// One layer with independently scripted revision and write count.
fn stamp(revision: u64, writes: u64, copied: bool) -> Vec<(u64, LayerState, bool)> {
    let state = LayerState {
        layer: LayerId::new("/index/ccting.db"),
        recorded_revision: Some("abc123".into()),
        writes,
        completion: IndexCompletion::Complete,
    };
    vec![(revision, state, copied)]
}

#[test]
fn read_settled_retries_only_while_the_stamps_move() {
    // (case, stamps read in order, reads in order (None: the read fails), expected, reads run)
    let rows: [(&str, &[(u64, u64)], &[Option<u32>], Expect, usize); 7] = [
        ("copied-in-moved", &[(1, 1), (1, 1), (1, 1), (1, 1)], &[Some(10), Some(20)], Expect::Read(20, 1), 2),
        ("settled", &[(1, 1), (1, 1)], &[Some(10)], Expect::Read(10, 1), 1),
        (
            "moved-once",
            &[(1, 1), (2, 2), (2, 2), (2, 2)],
            &[Some(10), Some(20)],
            Expect::Read(20, 2),
            2,
        ),
        (
            "revision-moved",
            &[(1, 7), (2, 7), (2, 7), (2, 7)],
            &[Some(10), Some(20)],
            Expect::Read(20, 7),
            2,
        ),
        (
            "always-moved",
            &[(1, 1), (2, 2), (3, 3), (4, 4), (5, 5), (6, 6)],
            &[Some(10), Some(20), Some(30)],
            Expect::Unsettled(6),
            3,
        ),
        ("error-settled", &[(1, 1), (1, 1)], &[None], Expect::Failed, 1),
        (
            "error-moved-then-good",
            &[(1, 1), (2, 2), (2, 2), (2, 2)],
            &[None, Some(20)],
            Expect::Read(20, 2),
            2,
        ),
    ];
    for (case, stamps, reads, expected, expected_reads) in rows {
        let stamps_read = Cell::new(0);
        let reads_run = Cell::new(0);
        let outcome = read_settled(
            || {
                let next = stamps[stamps_read.get()];
                stamps_read.set(stamps_read.get() + 1);
                Ok(stamp(next.0, next.1, case == "copied-in-moved" && stamps_read.get() > 1))
            },
            || {
                let next = reads[reads_run.get()];
                reads_run.set(reads_run.get() + 1);
                next.ok_or(StoreError::SchemaVersion {
                    found: 7,
                    expected: 9,
                })
            },
        );
        let got = match outcome {
            Ok(StateRead::Read { value, states }) => {
                assert_eq!(states.len(), 1, "{case}: one state per layer");
                Expect::Read(value, states[0].writes)
            }
            Ok(StateRead::Unsettled { states }) => Expect::Unsettled(states[0].writes),
            Err(StoreError::SchemaVersion {
                found: 7,
                expected: 9,
            }) => Expect::Failed,
            Err(other) => panic!("{case}: unexpected error {other:?}"),
        };
        assert_eq!(got, expected, "{case}");
        assert_eq!(reads_run.get(), expected_reads, "{case}: reads run");
    }
}
