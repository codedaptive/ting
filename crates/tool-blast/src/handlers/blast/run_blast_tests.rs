// codechi:test rit
use super::{run_blast, BlastArgs, BlastFocus, CheckedBlast};
use crate::blast::IncomingEdge;
use crate::test_support::{changed, node, FakeStore};
use tool_support::queries_shared::ChangedSet;

fn checked(depth: Option<u32>) -> CheckedBlast {
    CheckedBlast {
        format: "json",
        depth,
        diff: ChangedSet { basis: "working tree vs HEAD".into(), files: vec![changed("src/a.rs")] },
    }
}
/// `src/a.rs` changed, and `caller` in `lib/c.rs` reaches it only through a questionable call edge.
fn store() -> FakeStore {
    FakeStore {
        nodes: vec![node("file", "src/a.rs", "file", "L1-L9"), node("caller", "lib/c.rs", "function", "L1-L2")],
        edges: vec![IncomingEdge { source: "caller".into(), target: "file".into(), kind: "calls".into(), questionable: true }],
        ..Default::default()
    }
}

#[test]
fn report_walks_the_checked_diff_to_its_depth() {
    for depth in [Some(2), Some(1), None] {
        let report = run_blast(&store(), &checked(depth), &BlastArgs::default()).unwrap();
        assert_eq!(report.depth, depth);
        assert_eq!(report.basis, "working tree vs HEAD");
        assert_eq!(report.changed[0].path, "src/a.rs");
    }
}

#[test]
fn strict_excludes_a_questionable_dependent() {
    for (strict, expected) in [(false, vec![("caller", true)]), (true, vec![])] {
        let args = BlastArgs { strict, ..Default::default() };
        let report = run_blast(&store(), &checked(Some(2)), &args).unwrap();
        let impacted: Vec<(&str, bool)> =
            report.impacted.iter().map(|hit| (hit.node.id.as_str(), hit.questionable)).collect();
        assert_eq!(impacted, expected, "strict {strict}");
        assert_eq!(report.strict, strict);
    }
}

#[test]
fn a_focus_splits_off_the_dependents_outside_it() {
    let focus = BlastFocus { prefixes: Some(vec!["src".into()]), dirs: "src".into() };
    for (focus, expected) in [(None, None), (Some(focus), Some(("src", 1)))] {
        let args = BlastArgs { focus, ..Default::default() };
        let report = run_blast(&store(), &checked(Some(2)), &args).unwrap();
        let outside = report.outside_focus.as_ref().map(|outside| (outside.dirs.as_str(), outside.count));
        assert_eq!(outside, expected);
    }
}
