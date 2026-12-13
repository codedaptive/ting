use tool_support_checkpoint::{format_checkpoint_text, AnswerCheckpoint, Dirty};

fn checkpoint() -> AnswerCheckpoint {
    AnswerCheckpoint {
        head: None,
        dirty: Dirty::None,
        pending: None,
        fresh: false,
        waited_ms: 0,
        timed_out: false,
        sync_error: None,
    }
}

#[test]
fn only_an_unsuccessful_wait_needs_a_note() {
    for (pending, timed_out, error, note) in [
        (None, false, None, None),
        (Some(3), false, None, None),
        (Some(0), false, None, None),
        (Some(1), true, None, Some("1 file is pending")),
        (Some(3), false, Some("boom"), Some("could not be synced (boom); 3 files are pending")),
        (None, true, None, Some("an unknown number of files are pending")),
    ] {
        let cp = AnswerCheckpoint {
            pending,
            timed_out,
            fresh: pending == Some(0),
            waited_ms: if pending == Some(0) { 10 } else { 0 },
            sync_error: error.map(str::to_owned),
            ..checkpoint()
        };
        let text = format_checkpoint_text(&cp);
        assert_eq!(text.contains("Note:"), note.is_some(), "{text}");
        if let Some(note) = note {
            assert!(text.contains(note), "{text}");
        }
        if timed_out {
            assert!(text.contains("did not catch up within the time bound"), "{text}");
        }
    }
}
