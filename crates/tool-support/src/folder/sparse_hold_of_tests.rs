// codechi:test zut
use super::sparse_head_test_support::SparseHead;
use super::SparseHold::{Held, LeftOut, Unknown};
use super::{sparse_hold_of, SparseTop};

#[test]
fn sparse_hold_distinguishes_omitted_paths_from_unknown_membership() {
    let vcs = SparseHead { root: "repo".into(), ..Default::default() };
    let under = SparseTop::Under { top: "repo".into(), prefix: "sub/".into() };
    let left = SparseTop::Under { top: "repo".into(), prefix: "left/".into() };
    for (name, top, path, expected) in [
        ("held", &under, "held/a.rs", Held),
        ("left out", &left, "a.rs", LeftOut("repo".into())),
        ("faulty", &under, "faulty/a.rs", Unknown),
        ("absolute", &left, env!("CARGO_MANIFEST_DIR"), Held),
        ("held top", &SparseTop::Held, "left/a.rs", Held),
        ("unknown top", &SparseTop::Unknown, "held/a.rs", Unknown),
    ] {
        assert_eq!(sparse_hold_of(&vcs, top, path), expected, "{name}");
    }
}
