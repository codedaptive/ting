// codechi:test rit
use super::{checkpoint_args::CheckpointArgs, print_checkpoint::print_checkpoint};
use store::{IndexCompletion, LayerId, LayerState, StateRead};
use tool_support::checkpoint::{AnswerCheckpoint, Dirty};

fn timed_out() -> AnswerCheckpoint {
    AnswerCheckpoint { head: Some("abc123".into()), dirty: Dirty::None, pending: Some(2), fresh: false, waited_ms: 5, timed_out: true, sync_error: None }
}

fn fresh() -> AnswerCheckpoint {
    AnswerCheckpoint { head: Some("4e076e80da2779acfb84086b17f6173b0df5568e".into()), dirty: Dirty::None, pending: Some(0), fresh: true, waited_ms: 0, timed_out: false, sync_error: None }
}

/// An overlay layer that records no revision over a base at revision `abc`, top first.
fn states() -> Vec<LayerState> {
    let layer = |db: &str, revision: Option<&str>, writes| LayerState {
        layer: LayerId::new(db),
        recorded_revision: revision.map(str::to_string),
        writes,
        completion: IndexCompletion::Complete,
    };
    vec![layer("/wt/.ccting/ccting.db", None, 1), layer("/repo/.ccting/ccting.db", Some("abc"), 4)]
}

const INDEX: &str = "Index: no revision write 1\nIndex: abc write 4\n";
const INDEX_STATE: &str =
    "\"indexState\":[{\"folder\":\"/wt\",\"revision\":null,\"writes\":1},{\"folder\":\"/repo\",\"revision\":\"abc\",\"writes\":4}]";
const NOTE: &str = "Note: the index did not catch up within the time bound; 2 files are pending, and this answer may not reflect them.\n";

fn print(read: &StateRead<AnswerCheckpoint>, waiting: usize, fresh: bool, json: bool) -> (Result<i32, String>, String, String) {
    let args = CheckpointArgs { path: None, fresh, json, help: false };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let result = print_checkpoint(read, waiting, &args, &mut out, &mut err);
    (result, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn print_checkpoint_ends_with_the_index_state() {
    let read = |cp| StateRead::Read { value: cp, states: states() };
    let mut dirty = timed_out();
    dirty.dirty = Dirty::Hash("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string());
    let rows: [(&str, AnswerCheckpoint, bool, bool, i32, String, &str); 5] = [
        (
            "text not fresh: both lines then the Index lines on stdout",
            timed_out(),
            true,
            false,
            3,
            format!("Checkpoint: head=abc123 dirty=none pending=2 fresh=no\n{NOTE}{INDEX}"),
            "",
        ),
        (
            "json --fresh not fresh: indexState last, the note alone on stderr",
            timed_out(),
            true,
            true,
            3,
            format!("{{\"head\":\"abc123\",\"dirtyHash\":null,\"pending\":2,\"fresh\":false,\"waitedMs\":5,\"timedOut\":true,{INDEX_STATE}}}\n"),
            NOTE,
        ),
        (
            "json without --fresh writes no note",
            timed_out(),
            false,
            true,
            3,
            format!("{{\"head\":\"abc123\",\"dirtyHash\":null,\"pending\":2,\"fresh\":false,\"waitedMs\":5,\"timedOut\":true,{INDEX_STATE}}}\n"),
            "",
        ),
        (
            "json writes the dirty hash",
            dirty,
            false,
            true,
            3,
            format!("{{\"head\":\"abc123\",\"dirtyHash\":\"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\",\"pending\":2,\"fresh\":false,\"waitedMs\":5,\"timedOut\":true,{INDEX_STATE}}}\n"),
            "",
        ),
        (
            "fresh text: the golden line then the Index lines, exit 0",
            fresh(),
            false,
            false,
            0,
            format!("Checkpoint: head=4e076e80da2779acfb84086b17f6173b0df5568e dirty=none pending=0 fresh=yes\n{INDEX}"),
            "",
        ),
    ];
    for (name, cp, fresh, json, code, out, err) in rows {
        assert_eq!(print(&read(cp), 0, fresh, json), (Ok(code), out, err.to_string()), "{name}");
    }
}

#[test]
fn an_unsettled_read_is_not_fresh() {
    let read = StateRead::Unsettled { states: states() };
    let text = format!("May be missing edges: cut short by the index changing during all 3 reads\n{INDEX}");
    assert_eq!(print(&read, 0, false, false), (Ok(3), text, String::new()));
    let (code, out, err) = print(&read, 0, true, true);
    let json: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!((code, err.as_str()), (Ok(3), ""));
    assert_eq!(json["indexState"][1], serde_json::json!({"folder": "/repo", "revision": "abc", "writes": 4}));
    assert_eq!(json["completeness"]["reasons"][0]["kind"], "cut-short");
}

#[test]
fn print_checkpoint_text_gives_incomplete_index_alone_from_an_unfinished_index() {
    let finished_or = |completion| {
        let mut layers = states();
        layers[0].completion = completion;
        StateRead::Read { value: fresh(), states: layers }
    };
    let head = "Checkpoint: head=4e076e80da2779acfb84086b17f6173b0df5568e dirty=none pending=0 fresh=yes\n";
    let line = "May be missing edges: the index's last build or sync did not finish in /wt, and a sync is finishing it\n";
    let rows = [
        ("unfinished: the completeness line before the Index lines", IndexCompletion::Incomplete, 0, format!("{head}{line}{INDEX}")),
        ("unfinished with waiting references", IndexCompletion::Incomplete, 166_980,
            format!("{head}May be missing edges: the index's last build or sync did not finish in /wt, and a sync is finishing it: 166,980 references wait for resolution\n{INDEX}")),
        ("unrecorded: the same line", IndexCompletion::Unrecorded, 0, format!("{head}{line}{INDEX}")),
        ("finished: no completeness line", IndexCompletion::Complete, 0, format!("{head}{INDEX}")),
    ];
    for (name, completion, waiting, out) in rows {
        assert_eq!(print(&finished_or(completion), waiting, false, false), (Ok(0), out, String::new()), "{name}");
    }
}
