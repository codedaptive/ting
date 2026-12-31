use super::noop_sync_facts::NoopSyncFacts;
use super::noop_sync_proven::noop_sync_proven;
use ::repo_state::PendingChangeCounts;
use ::server_core::protocol::QueuePlace;
use ::store::IndexCompletion;

#[test]
fn noop_sync_proven_requires_every_fact() {
    let ready = || NoopSyncFacts {
        completion: Some(IndexCompletion::Complete),
        job: Some(QueuePlace::NotQueued),
        layer: false,
        head: Some("abc".into()),
        recorded_commit: Some("abc".into()),
        checkpoint: Some(vec![]),
        dirty_now: Some(vec![]),
        scope_now: Some("scope".into()),
        recorded_scope: Some("scope".into()),
        copied_in: Some(false),
        changes: Some(PendingChangeCounts { added: 0, modified: 0, removed: 0 }),
        recorded_module_config: Some("cfg".into()),
        module_config_now: Some("cfg".into()),
    };
    let no_git = || NoopSyncFacts {
        head: None,
        recorded_commit: None,
        checkpoint: None,
        dirty_now: None,
        scope_now: None,
        recorded_scope: None,
        ..ready()
    };
    let rows = [
        ("plain", ready(), true),
        ("own layer", NoopSyncFacts { layer: true, ..ready() }, false),
        ("incomplete", NoopSyncFacts { completion: Some(IndexCompletion::Incomplete), ..ready() }, false),
        ("unrecorded", NoopSyncFacts { completion: Some(IndexCompletion::Unrecorded), ..ready() }, false),
        ("read failed", NoopSyncFacts { completion: None, ..ready() }, false),
        ("queued", NoopSyncFacts {
            job: Some(QueuePlace::Queued { jobs_ahead: 0, cold_builds_ahead: 0 }), ..ready()
        }, false),
        ("running", NoopSyncFacts { job: Some(QueuePlace::Running), ..ready() }, false),
        ("unknown job", NoopSyncFacts { job: None, ..ready() }, false),
        ("copied in", NoopSyncFacts { copied_in: Some(true), ..ready() }, false),
        ("unknown copy mark", NoopSyncFacts { copied_in: None, ..ready() }, false),
        ("pending", NoopSyncFacts {
            changes: Some(PendingChangeCounts { added: 0, modified: 1, removed: 0 }), ..ready()
        }, false),
        ("past bound", NoopSyncFacts { changes: None, ..ready() }, false),
        ("commit differs", NoopSyncFacts { recorded_commit: Some("old".into()), ..ready() }, false),
        ("recorded paths", NoopSyncFacts { checkpoint: Some(vec!["a.rs".into()]), ..ready() }, false),
        ("no checkpoint at head", NoopSyncFacts { checkpoint: None, ..ready() }, false),
        ("dirty now", NoopSyncFacts { dirty_now: Some(vec!["a.rs".into()]), ..ready() }, false),
        ("unknown dirty paths", NoopSyncFacts { dirty_now: None, ..ready() }, false),
        ("changed scope", NoopSyncFacts { scope_now: Some("other".into()), ..ready() }, false),
        ("missing scope", NoopSyncFacts { recorded_scope: None, ..ready() }, false),
        ("module config differs", NoopSyncFacts { module_config_now: Some("other".into()), ..ready() }, false),
        ("no module config record", NoopSyncFacts {
            recorded_module_config: None,
            module_config_now: None,
            ..ready()
        }, false),
        ("module config unread", NoopSyncFacts { module_config_now: None, ..ready() }, false),
        ("no git", no_git(), false),
        ("empty head", NoopSyncFacts { head: Some(" ".into()), recorded_commit: Some(" ".into()), ..ready() }, false),
    ];
    for (name, facts, expected) in rows {
        assert_eq!(noop_sync_proven(&facts), expected, "{name}");
    }
}
