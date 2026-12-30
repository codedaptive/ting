// codechi:test zut
use super::sparse_head_test_support::SparseHead;
use super::SparseHold::{Held, LeftOut, Unknown};
use super::{sparse_hold_of, SparseTop};

#[test]
fn sparse_hold_distinguishes_omitted_paths_from_unknown_membership() {
    let vcs = SparseHead { root: "repo".into(), ..Default::default() };
    let under = SparseTop::Under { top: "repo".into(), prefix: "sub/".into(), left_out: Some(Default::default()) };
    let left = SparseTop::Under { top: "repo".into(), prefix: "left/".into(), left_out: Some(Default::default()) };
    let absent_top = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("sparse-hold-absent-fixture");
    let indexed = SparseTop::Under {
        top: absent_top.clone(), prefix: "".into(), left_out: Some(["a.rs".to_string()].into()),
    };
    let empty = SparseTop::Under {
        top: absent_top.clone(), prefix: "".into(), left_out: Some(Default::default()),
    };
    let unread = SparseTop::Under { top: "repo".into(), prefix: "sub/".into(), left_out: None };
    for (name, top, path, expected) in [
        ("unread left-out set for held path", &unread, "held/a.rs", Unknown),
        ("absent indexed path", &indexed, "a.rs", LeftOut(absent_top.clone())),
        ("absent path empty set", &empty, "a.rs", Held),
        ("absent path not indexed", &indexed, "b.rs", Held),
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
