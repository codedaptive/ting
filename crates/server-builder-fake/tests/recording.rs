use builder_protocol::EnsureOutcome;
use server_builder_fake::RecordingBuilder;
use server_builder_api::{ProjectBuilder, NO_INDEX};
use std::path::Path;

#[test]
fn stopped() {
    let builder = RecordingBuilder::<String, Vec<String>>::default();
    *builder.outcome.lock().unwrap() = Some(EnsureOutcome::Building { root: "/project".into() });
    server_builder_api::contracts::project_builder(&builder);
    assert_eq!(builder.asked(), ["release /project", "stop"]);
}

#[test]
fn requests() {
    let builder = RecordingBuilder::<String, Vec<String>>::default();
    let root = Path::new("/project");
    assert_eq!(builder.ensure(root, root), NO_INDEX);
    let snapshot = builder.asked();
    let ready = EnsureOutcome::Ready { root: "/project".into() };
    *builder.outcome.lock().unwrap() = Some(ready.clone());
    assert_eq!(builder.ensure_in(root, root, None), ready);
    assert_eq!(builder.ensure_in(root, root, Some("alt")), NO_INDEX);
    builder.release(root);
    assert_eq!(snapshot, ["ensure /project /project"]);
    assert_eq!(builder.asked(), [
        "ensure /project /project", "ensure /project /project",
        "ensure /project /project in alt", "release /project"
    ]);
}

#[test]
fn holds_control_sync() {
    let mut builder = RecordingBuilder::<String, Vec<String>>::default();
    builder.take_holds = true;
    builder.not_held = Some("not held".into());
    builder.answer = Some(Ok(None));
    let root = Path::new("/checkout");
    assert!(matches!(builder.sync(root), Some(Err(ref e)) if e == "not held"));
    assert_eq!(builder.ensure(root, root), EnsureOutcome::Ready { root: "/checkout".into() });
    assert!(builder.freshness(root).is_some());
    assert!(matches!(builder.sync(root), Some(Ok(None))));
    builder.release(root);
    assert!(builder.freshness(root).is_none());
    assert!(matches!(builder.sync(root), Some(Err(ref e)) if e == "not held"));
}

#[test]
fn releases_are_scoped_to_the_requested_folder() {
    let mut builder = RecordingBuilder::<(), ()>::default();
    builder.take_holds = true;
    let root = Path::new("/checkout");
    builder.ensure(root, root);
    builder.release_in(root, Some("other"));
    assert!(builder.freshness(root).is_some());
    builder.release_in(root, None);
    assert!(builder.freshness(root).is_none());
    builder.stop();
    builder.release_in(root, None);
    assert_eq!(*builder.asked_in.lock().unwrap(), [
        ("release_in", root.into(), Some("other".into())),
        ("release_in", root.into(), None),
    ]);
}
