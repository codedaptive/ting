// codechi:test rit
use super::test_builder::RecordingBuilder;
use super::{ProjectBuilder, ProjectEnsureOutcome};
use ::builder::BuilderFreshness;
use std::path::Path;

#[test]
fn ensure_records_the_request_and_returns_the_configured_outcome() {
    let builder = RecordingBuilder::default();
    assert_eq!(builder.ensure(Path::new("/r"), Path::new("/r")), ProjectEnsureOutcome::default());
    let ready = ProjectEnsureOutcome::Ready { root: "/r".into() };
    *builder.outcome.lock().unwrap() = ready.clone();
    assert_eq!(builder.ensure(Path::new("/r/src"), Path::new("/r")), ready);
    assert_eq!(builder.asked(), ["ensure /r /r", "ensure /r/src /r"]);
}

#[test]
fn ensure_in_is_ensure_for_the_servers_folder_and_records_a_named_folder_with_the_default_outcome() {
    let ready = ProjectEnsureOutcome::Ready { root: "/r".into() };
    // (case, folder, outcome, request recorded)
    let rows = [
        ("server's own folder", None, ready.clone(), "ensure /r/src /r"),
        ("named folder", Some(".custom"), ProjectEnsureOutcome::default(), "ensure /r/src /r in .custom"),
    ];
    for (case, folder, expected, line) in rows {
        let builder = RecordingBuilder::default();
        *builder.outcome.lock().unwrap() = ready.clone();
        assert_eq!(builder.ensure_in(Path::new("/r/src"), Path::new("/r"), folder), expected, "{case}");
        assert_eq!(builder.asked(), [line], "{case}");
    }
}

#[test]
fn freshness_reads_only_the_configured_roots_push_without_recording_a_request() {
    let builder = RecordingBuilder::default();
    assert!(builder.freshness(Path::new("/r")).is_none());
    let fresh = BuilderFreshness {
        root: "/r".into(), watching: false, caught_up: false, degraded_reason: Some("limit".into()),
        recovering: true, pending_files: vec!["src/a.rs".into()],
    };
    *builder.fresh.lock().unwrap() = Some(fresh.clone());
    assert_eq!(builder.freshness(Path::new("/r")), Some(fresh));
    assert!(builder.freshness(Path::new("/other")).is_none());
    assert!(builder.asked().is_empty());
}
