use super::guarded_paths;
use super::PathAdmission::{Admitted, Refused, Undecided};
use super::RefusalReason::{NotIndexable, NotRead, OutsideRoot};
use super::RefusedPath;
use ::index::ScopeVerdict;

#[test]
fn guarded_paths_sort_and_dedup_admissions_but_keep_refusals_as_requested() {
    let paths = ["./z.rs", "z/../x.rs", "a.rs", "./sparse.rs", "z.rs", "./a.bin"].map(str::to_owned);
    let admissions = vec![
        Admitted("z.rs".into()),
        Refused(OutsideRoot),
        Admitted("a.rs".into()),
        Undecided(ScopeVerdict::SparseUnread),
        Admitted("z.rs".into()),
        Refused(NotIndexable),
    ];
    let (accepted, refused) = guarded_paths(&paths, admissions);
    assert_eq!(accepted, ["a.rs", "z.rs"]);
    assert_eq!(
        refused,
        [
            RefusedPath { path: "z/../x.rs".into(), reason: OutsideRoot },
            RefusedPath { path: "./sparse.rs".into(), reason: NotRead },
            RefusedPath { path: "./a.bin".into(), reason: NotIndexable },
        ]
    );
}
