// codechi:test rit
use super::format_checkpoint_json::format_checkpoint_json;
use store::{IndexCompletion, LayerId, LayerState};
use tool_support::checkpoint::{AnswerCheckpoint, Dirty, format_checkpoint_text};

fn clean() -> AnswerCheckpoint {
    AnswerCheckpoint { head: Some("4e076e80da2779acfb84086b17f6173b0df5568e".into()), dirty: Dirty::None, pending: Some(0), fresh: true, waited_ms: 0, timed_out: false, sync_error: None }
}

/// One layer at `/repo` whose recorded revision is `abc`, written 4 times.
fn states() -> Vec<LayerState> {
    vec![LayerState {
        layer: LayerId::new("/repo/.ccting/ccting.db"),
        recorded_revision: Some("abc".to_string()),
        writes: 4,
        completion: IndexCompletion::Complete,
    }]
}

const INDEX_STATE: &str = "\"indexState\":[{\"folder\":\"/repo\",\"revision\":\"abc\",\"writes\":4}]";

#[test]
fn clean_fresh_json_matches_golden() {
    assert_eq!(format_checkpoint_json(&clean(), &states(), 0), format!("{{\"head\":\"4e076e80da2779acfb84086b17f6173b0df5568e\",\"dirtyHash\":null,\"pending\":0,\"fresh\":true,\"waitedMs\":0,\"timedOut\":false,{INDEX_STATE}}}"));
}

#[test]
fn rit_clean_fresh_text_matches_golden() {
    assert_eq!(format_checkpoint_text(&clean()), "Checkpoint: head=4e076e80da2779acfb84086b17f6173b0df5568e dirty=none pending=0 fresh=yes");
}

#[test]
fn hash_dirty_with_null_head_and_pending_and_escaped_strings_serialize_in_order() {
    let cp = AnswerCheckpoint { head: None, dirty: Dirty::Hash("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string()), pending: None, fresh: false, waited_ms: 17, timed_out: true, sync_error: Some("say \"no\"\n".into()) };
    assert_eq!(format_checkpoint_json(&cp, &states(), 0), format!("{{\"head\":null,\"dirtyHash\":\"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\",\"pending\":null,\"fresh\":false,\"waitedMs\":17,\"timedOut\":true,\"syncError\":\"say \\\"no\\\"\\n\",{INDEX_STATE}}}"));
}

#[test]
fn head_is_json_escaped() {
    let mut cp = clean();
    cp.head = Some("a\"b\\c".into());
    assert_eq!(format_checkpoint_json(&cp, &states(), 0), format!("{{\"head\":\"a\\\"b\\\\c\",\"dirtyHash\":null,\"pending\":0,\"fresh\":true,\"waitedMs\":0,\"timedOut\":false,{INDEX_STATE}}}"));
}

#[test]
fn index_state_is_the_last_key_one_entry_per_layer_top_first() {
    let mut layers = vec![LayerState {
        layer: LayerId::new("/wt/.ccting/ccting.db"),
        recorded_revision: Some(String::new()),
        writes: 0,
        completion: IndexCompletion::Complete,
    }];
    layers.extend(states());
    assert_eq!(
        format_checkpoint_json(&clean(), &layers, 0),
        "{\"head\":\"4e076e80da2779acfb84086b17f6173b0df5568e\",\"dirtyHash\":null,\"pending\":0,\"fresh\":true,\"waitedMs\":0,\"timedOut\":false,\
         \"indexState\":[{\"folder\":\"/wt\",\"revision\":null,\"writes\":0},{\"folder\":\"/repo\",\"revision\":\"abc\",\"writes\":4}]}"
    );
}

#[test]
fn completeness_precedes_index_state_only_from_an_unfinished_or_unrecorded_index() {
    let head = "{\"head\":\"4e076e80da2779acfb84086b17f6173b0df5568e\",\"dirtyHash\":null,\"pending\":0,\"fresh\":true,\"waitedMs\":0,\"timedOut\":false,";
    let completeness = "\"completeness\":{\"complete\":false,\"reasons\":[{\"kind\":\"incomplete-index\",\"detail\":\"the index's last build or sync did not finish in /repo, and a sync is finishing it\"}]},";
    let with_waiting = "\"completeness\":{\"complete\":false,\"reasons\":[{\"kind\":\"incomplete-index\",\"detail\":\"the index's last build or sync did not finish in /repo, and a sync is finishing it: 166,980 references wait for resolution\"}]},";
    let rows = [
        ("waiting", IndexCompletion::Incomplete, 166_980, format!("{head}{with_waiting}{INDEX_STATE}}}")),
        ("unfinished", IndexCompletion::Incomplete, 0, format!("{head}{completeness}{INDEX_STATE}}}")),
        ("unrecorded", IndexCompletion::Unrecorded, 0, format!("{head}{completeness}{INDEX_STATE}}}")),
        ("finished", IndexCompletion::Complete, 0, format!("{head}{INDEX_STATE}}}")),
    ];
    for (name, completion, waiting, expected) in rows {
        let mut layers = states();
        layers[0].completion = completion;
        assert_eq!(format_checkpoint_json(&clean(), &layers, waiting), expected, "{name}");
    }
}
