// codechi:test zut
use super::builder_queue_empty;
use ::server_host::builder::{ProjectBuilder, ProjectEnsureOutcome};
use std::path::Path;

struct Builder(Option<bool>);

impl ProjectBuilder for Builder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}

    fn queue_empty(&self) -> Option<bool> {
        self.0
    }
}

#[test]
fn builder_queue_empty_requires_an_absent_builder_or_confirmed_empty_queue() {
    let rows: [(&str, Option<&dyn ProjectBuilder>, bool); 4] = [
        ("absent", None, true),
        ("unknown", Some(&Builder(None)), false),
        ("empty", Some(&Builder(Some(true))), true),
        ("queued", Some(&Builder(Some(false))), false),
    ];
    for (case, builder, expected) in rows {
        assert_eq!(builder_queue_empty(builder), expected, "{case}");
    }
}
