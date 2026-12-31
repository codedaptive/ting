// codechi:test zit
use super::{AnswerCheckpoint, Dirty};

fn base() -> AnswerCheckpoint {
    AnswerCheckpoint {
        head: Some("abc123".into()),
        dirty: Dirty::None,
        pending: Some(0),
        fresh: true,
        waited_ms: 0,
        timed_out: false,
        sync_error: None,
    }
}

#[test]
fn a_clone_is_equal_and_a_change_to_any_one_field_is_not() {
    assert_eq!(base().clone(), base());
    let variants = [
        AnswerCheckpoint {
            head: None,
            ..base()
        },
        AnswerCheckpoint {
            dirty: Dirty::Hash("ab".into()),
            ..base()
        },
        AnswerCheckpoint {
            pending: Some(1),
            ..base()
        },
        AnswerCheckpoint {
            fresh: false,
            ..base()
        },
        AnswerCheckpoint {
            waited_ms: 5,
            ..base()
        },
        AnswerCheckpoint {
            timed_out: true,
            ..base()
        },
        AnswerCheckpoint {
            sync_error: Some("boom".into()),
            ..base()
        },
    ];
    for variant in variants {
        assert_ne!(variant, base(), "{variant:?}");
    }
}
