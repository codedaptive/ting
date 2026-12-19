// codechi:test rit
use super::test_builder::RecordingBuilder;
use super::ProjectBuilder;
use std::path::Path;
use std::sync::Arc;

#[test]
fn layer_state_defaults_to_unknown() {
    assert_eq!(RecordingBuilder::default().layer_state_in(Path::new("/r"), None, false), None);
}

#[test]
fn queue_place_defaults_to_unknown() {
    assert_eq!(PlainBuilder::default().queue_place_in(Path::new("/r"), None, false), None);
}

#[test]
fn queue_empty_defaults_to_unknown() {
    assert_eq!(RecordingBuilder::default().queue_empty(), None);
}

#[test]
fn fresh_sync_defaults_to_none() {
    let builder = RecordingBuilder::default();
    assert!(builder.sync(Path::new("/fresh/root")).is_none());
}

#[test]
fn sync_paths_defaults_to_none() {
    let builder = RecordingBuilder::default();
    assert!(builder.sync_paths(Path::new("/fresh/root"), &["src/a.rs".into()]).is_none());
}

#[test]
fn register_defaults_to_none() {
    let builder = RecordingBuilder::default();
    assert!(builder.register(Path::new("/r"), "/b", ::builder::registry::ProjectKind::Overlay, None).is_none());
}

#[test]
fn catch_up_start_defaults_to_none() {
    let builder = RecordingBuilder::default();
    assert!(builder.catch_up_start(Path::new("/r"), None).is_none());
}

#[test]
fn maintenance_defaults_to_none() {
    let builder = RecordingBuilder::default();
    assert!(builder.run_maintenance().is_none());
}

#[test]
fn a_builder_is_shareable_as_a_trait_object_across_threads() {
    let recording = Arc::new(RecordingBuilder::default());
    let builder: Arc<dyn ProjectBuilder> = recording.clone();
    std::thread::spawn(move || builder.ensure(Path::new("/r/src"), Path::new("/r")))
        .join()
        .unwrap();
    assert_eq!(recording.asked(), ["ensure /r/src /r"]);
}

/// Answers every plain form with something and records each plain call, so a test sees which forms were reached.
#[derive(Default)]
struct PlainBuilder {
    asked: std::sync::Mutex<Vec<&'static str>>,
}

impl PlainBuilder {
    fn record(&self, form: &'static str) {
        self.asked.lock().unwrap().push(form);
    }
}

impl ProjectBuilder for PlainBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> super::ProjectEnsureOutcome {
        self.record("ensure");
        super::ProjectEnsureOutcome::Ready { root: "/r".into() }
    }
    fn freshness(&self, _: &Path) -> Option<::builder::BuilderFreshness> {
        self.record("freshness");
        Some(::builder::BuilderFreshness {
            root: "/r".into(),
            watching: true,
            caught_up: true,
            degraded_reason: None,
            recovering: false,
            pending_files: vec![],
        })
    }
    fn sync(&self, _: &Path) -> Option<Result<::builder::SyncAnswer, ::watch_sync::WatchSyncError>> {
        self.record("sync");
        Some(Ok(crate::builder::synced(&[], &[], &[])))
    }
    fn sync_paths(
        &self,
        _: &Path,
        _: &[String],
    ) -> Option<Result<::builder::PathsSync, ::watch_sync::WatchSyncError>> {
        self.record("sync_paths");
        Some(Err(::watch_sync::WatchSyncError::Failed("plain".into())))
    }
    fn seed(&self, _: &Path) -> Option<::builder::SeedOutcome> {
        self.record("seed");
        Some(::builder::SeedOutcome::NoSibling)
    }
    fn release(&self, _: &Path) {
        self.record("release");
    }
    fn stop(&self) {}
}

#[test]
fn folder_forms_default_to_the_plain_form_for_none_and_to_no_help_for_a_named_folder() {
    // Each form's answer as "answered" (the plain form's Some or Ready) or "none" (None or the default outcome);
    // release_in answers nothing, so it reads "none" and the record shows whether `release` was reached.
    let forms: [(&str, fn(&PlainBuilder, Option<&str>) -> bool); 6] = [
        ("ensure", |b, f| b.ensure_in(Path::new("/r/src"), Path::new("/r"), f) != super::ProjectEnsureOutcome::default()),
        ("freshness", |b, f| b.freshness_in(Path::new("/r"), f).is_some()),
        ("sync", |b, f| b.sync_in(Path::new("/r"), f).is_some()),
        ("sync_paths", |b, f| b.sync_paths_in(Path::new("/r"), &["src/a.rs".into()], f).is_some()),
        ("seed", |b, f| b.seed_in(Path::new("/r"), f).is_some()),
        ("release", |b, f| {
            b.release_in(Path::new("/r"), f);
            false
        }),
    ];
    let rows: [(Option<&str>, [bool; 6], &[&str]); 2] = [
        (None, [true, true, true, true, true, false], &["ensure", "freshness", "sync", "sync_paths", "seed", "release"]),
        (Some(".cg-alt"), [false; 6], &[]),
    ];
    for (folder, answered, asked) in rows {
        let builder = PlainBuilder::default();
        for ((form, ask), expected) in forms.iter().zip(answered) {
            assert_eq!(ask(&builder, folder), expected, "{form} {folder:?}");
        }
        assert_eq!(*builder.asked.lock().unwrap(), asked, "{folder:?}");
    }
}
