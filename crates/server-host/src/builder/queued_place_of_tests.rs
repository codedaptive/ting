use super::{queued_place_of, ProjectBuilder, ProjectEnsureOutcome};
use ::server_core::protocol::{QueuePlace, QueuedPlace};
use std::path::Path;

struct QueueBuilder(Option<QueuePlace>, std::sync::OnceLock<bool>);

impl ProjectBuilder for QueueBuilder {
    fn queue_place_in(&self, root: &Path, key: Option<&str>, ask: bool) -> Option<QueuePlace> {
        assert_eq!((root, key), (Path::new("/r"), Some(".custom")));
        self.1.set(ask).unwrap();
        self.0.clone()
    }

    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        unreachable!()
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

#[test]
fn zut_queued_place_of_counts_only_waiting_jobs() {
    for (place, expected) in [
        (Some(QueuePlace::Queued { jobs_ahead: 2, cold_builds_ahead: 0 }), Some(QueuedPlace { jobs_ahead: 2, cold_builds_ahead: 0 })),
        (Some(QueuePlace::Queued { jobs_ahead: 0, cold_builds_ahead: 3 }), Some(QueuedPlace { jobs_ahead: 0, cold_builds_ahead: 3 })),
        (Some(QueuePlace::Running), None),
        (None, None),
    ] {
        let builder = QueueBuilder(place, Default::default());
        assert_eq!(queued_place_of(&builder, Path::new("/r"), Some(".custom")), expected, "{:?}", builder.0);
        assert_eq!(builder.1.get(), Some(&true));
    }
}
