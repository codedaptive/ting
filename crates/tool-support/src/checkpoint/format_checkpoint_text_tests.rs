// codechi:test zit
use super::{format_checkpoint_text, AnswerCheckpoint, Dirty};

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
fn zut_clean_fresh_text_matches_golden() {
    let cp = AnswerCheckpoint {
        head: Some("4e076e80da2779acfb84086b17f6173b0df5568e".into()),
        dirty: Dirty::None,
        pending: Some(0),
        fresh: true,
        ..checkpoint()
    };
    assert_eq!(
        format_checkpoint_text(&cp),
        "Checkpoint: head=4e076e80da2779acfb84086b17f6173b0df5568e dirty=none pending=0 fresh=yes"
    );
}

#[test]
fn zut_a_dirty_hash_prints_as_it_is() {
    let cp = AnswerCheckpoint {
        dirty: Dirty::Hash(
            "d454b28f6ed64468904d35027448f6c0f4fb12a9fa20c7bd0b3f1b9c7af068cf".into(),
        ),
        ..checkpoint()
    };
    assert_eq!(format_checkpoint_text(&cp), "Checkpoint: head=none dirty=d454b28f6ed64468904d35027448f6c0f4fb12a9fa20c7bd0b3f1b9c7af068cf pending=unknown fresh=no");
}

#[test]
fn formats_fresh_checkpoint_with_full_head() {
    let cp = AnswerCheckpoint {
        head: Some("4e076e80da2779acfb84086b17f6173b0df5568e".into()),
        dirty: Dirty::None,
        pending: Some(0),
        fresh: true,
        ..checkpoint()
    };
    assert_eq!(
        format_checkpoint_text(&cp),
        "Checkpoint: head=4e076e80da2779acfb84086b17f6173b0df5568e dirty=none pending=0 fresh=yes"
    );
}

#[test]
fn zut_no_head_clean_and_unknown_pending_without_wait_have_no_note() {
    assert_eq!(
        format_checkpoint_text(&checkpoint()),
        "Checkpoint: head=none dirty=none pending=unknown fresh=no"
    );
}

#[test]
fn pending_without_wait_has_no_note() {
    let cp = AnswerCheckpoint {
        pending: Some(3),
        ..checkpoint()
    };
    assert_eq!(
        format_checkpoint_text(&cp),
        "Checkpoint: head=none dirty=none pending=3 fresh=no"
    );
}

#[test]
fn timeout_uses_singular_pending_note() {
    let cp = AnswerCheckpoint {
        pending: Some(1),
        timed_out: true,
        ..checkpoint()
    };
    assert_eq!(format_checkpoint_text(&cp), "Checkpoint: head=none dirty=none pending=1 fresh=no\nNote: the index did not catch up within the time bound; 1 file is pending, and this answer may not reflect them.");
}

#[test]
fn sync_failure_uses_plural_pending_note() {
    let cp = AnswerCheckpoint {
        pending: Some(3),
        waited_ms: 5,
        sync_error: Some("boom".into()),
        ..checkpoint()
    };
    assert_eq!(format_checkpoint_text(&cp), "Checkpoint: head=none dirty=none pending=3 fresh=no\nNote: the index could not be synced (boom); 3 files are pending, and this answer may not reflect them.");
}

#[test]
fn timeout_with_unknown_pending_uses_unknown_count_note() {
    let cp = AnswerCheckpoint {
        timed_out: true,
        ..checkpoint()
    };
    assert_eq!(format_checkpoint_text(&cp), "Checkpoint: head=none dirty=none pending=unknown fresh=no\nNote: the index did not catch up within the time bound; an unknown number of files are pending, and this answer may not reflect them.");
}

#[test]
fn fresh_after_wait_suppresses_note() {
    let cp = AnswerCheckpoint {
        pending: Some(0),
        fresh: true,
        waited_ms: 10,
        ..checkpoint()
    };
    assert_eq!(
        format_checkpoint_text(&cp),
        "Checkpoint: head=none dirty=none pending=0 fresh=yes"
    );
}
