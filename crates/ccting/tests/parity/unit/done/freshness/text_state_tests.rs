// codechi:test zut
use crate::done::freshness::{split_raw, text_state, IndexLayer, NamedState};

fn layer(revision: Option<&str>, writes: u64) -> IndexLayer {
    IndexLayer { revision: revision.map(str::to_string), writes }
}

fn state(layers: Vec<IndexLayer>, stale: &[&str], line: usize, incomplete: bool, unsettled: bool) -> NamedState {
    NamedState { layers, stale: stale.iter().map(|path| path.to_string()).collect(), line, incomplete, unsettled }
}

#[test]
fn zut_text_state() {
    for (case, raw, expected) in [
        (
            "spec: a layer with no revision",
            "- a (method) - a.swift:3\n\nComplete.\nIndex: no revision write 0\n--- exit 0 ---\n",
            Ok(state(vec![layer(None, 0)], &[], 4, false, false)),
        ),
        (
            "spec: a layered answer, one Index line per layer, top first",
            "entry\n\nComplete.\nIndex: 1111111aaaa write 3\nIndex: 2222222bbbb write 7\n--- exit 0 ---\n",
            Ok(state(vec![layer(Some("1111111aaaa"), 3), layer(Some("2222222bbbb"), 7)], &[], 4, false, false)),
        ),
        (
            "spec: Stale lines after the completeness line, before the Index lines",
            "entry\n\nMay be missing edges: 2 files differ on disk from the index: a.rs, b.rs\nStale: a.rs\nStale: b.rs\nIndex: 1111111 write 2\n--- exit 0 ---\n",
            Ok(state(vec![layer(Some("1111111"), 2)], &["a.rs", "b.rs"], 6, false, false)),
        ),
        (
            "an answer with no completeness line, then the fresh Checkpoint footer",
            "entry\n\nIndex: 1111111 write 1\n\nCheckpoint: head=1111111 dirty=none pending=0 fresh=yes\nNote: waited\n--- exit 0 ---\n",
            Ok(state(vec![layer(Some("1111111"), 1)], &[], 3, false, false)),
        ),
        (
            "spec: grep's zero hits put the note, Stale and Index lines on stderr",
            "--- stderr ---\nNo matches for \"x\"\n\nStale: a.rs\nIndex: 1111111 write 1\n--- exit 0 ---\n",
            Ok(state(vec![layer(Some("1111111"), 1)], &["a.rs"], 5, false, false)),
        ),
        (
            "spec rule 46: incomplete-index",
            "entry\n\nMay be missing edges: the index's last build or sync did not finish, and a sync is finishing it: 166,980 references wait for resolution\nIndex: no revision write 0\n--- exit 0 ---\n",
            Ok(state(vec![layer(None, 0)], &[], 4, true, false)),
        ),
        (
            "spec rule 46 (#31303): incomplete-index naming the unfinished layers",
            "entry\n\nMay be missing edges: the index's last build or sync did not finish in a, b, c, d, e, +2 more, and a sync is finishing it: 166,980 references wait for resolution\nIndex: no revision write 0\n--- exit 0 ---\n",
            Ok(state(vec![layer(None, 0)], &[], 4, true, false)),
        ),
        (
            "named layers with no sync clause",
            "May be missing edges: the index's last build or sync did not finish in a, b\nIndex: no revision write 0\n--- exit 0 ---\n",
            Ok(state(vec![layer(None, 0)], &[], 2, false, false)),
        ),
        (
            "the bare old wording, no sync clause",
            "May be missing edges: the index's last build or sync did not finish\nIndex: no revision write 0\n--- exit 0 ---\n",
            Ok(state(vec![layer(None, 0)], &[], 2, false, false)),
        ),
        (
            "an unsettled read: the cut-short completeness and the last states seen",
            "May be missing edges: cut short by the index changing during all 3 reads\nIndex: 1111111 write 4\n--- exit 0 ---\n",
            Ok(state(vec![layer(Some("1111111"), 4)], &[], 2, false, true)),
        ),
        (
            "spec rule 55: a Folder line after the Stale lines, before the Index line",
            "entry\n\nMay be missing edges: the index's last build or sync did not finish, and a sync is finishing it: 1 reference waits for resolution\nStale: a.rs\nStale: b.rs\nFolder: 2222222\nIndex: 1111111 write 2\n--- exit 0 ---\n",
            Ok(state(vec![layer(Some("1111111"), 2)], &["a.rs", "b.rs"], 7, true, false)),
        ),
        (
            "spec rule 55: a Folder line at no revision, no Stale lines",
            "entry\n\nMay be missing edges: cut short by the index changing during all 3 reads\nFolder: no revision\nIndex: 1111111 write 2\n--- exit 0 ---\n",
            Ok(state(vec![layer(Some("1111111"), 2)], &[], 5, false, true)),
        ),
        (
            "no Index line",
            "entry\n\nComplete.\n--- exit 0 ---\n",
            Err("no `Index: <revision> write <count>` line ends its stdout"),
        ),
        (
            "an Index line with no count",
            "entry\nIndex: 1111111\n--- exit 0 ---\n",
            Err("line 2: not `Index: <revision> write <count>`"),
        ),
        (
            "a Stale line before the completeness line",
            "entry\nStale: a.rs\nComplete.\nIndex: 1111111 write 1\n--- exit 0 ---\n",
            Err("line 2: a state line outside the foot"),
        ),
    ] {
        let got = text_state(&split_raw(raw));
        match expected {
            Ok(expected) => assert_eq!(got, Ok(expected), "{case}"),
            Err(words) => {
                let why = got.expect_err(case);
                assert!(why.starts_with(words), "{case}: {why}");
            }
        }
    }
}
