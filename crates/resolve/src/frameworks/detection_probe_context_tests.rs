// codechi:test zit
use super::detection_probe_context::DetectionProbeContext;
use ::resolve_base::context::{ColdContext, ResolutionContext};
use ::resolve_base::test_support::DirectorySource;
use ::shared::DirState;
use std::path::Path;
use std::sync::Arc;

#[test]
fn zut_detection_probe_records_directory_evidence() {
    let inner = ColdContext::with_source(
        Path::new("/project"),
        &[],
        &[],
        &[],
        &[],
        Arc::new(DirectorySource::default()),
    );
    for (path, state, directory, unread) in [
        ("dir", DirState::Dir, true, false),
        ("missing", DirState::NotDir, false, false),
        ("unread", DirState::NotRead, false, true),
    ] {
        let probe = DetectionProbeContext::new(&inner);
        assert!(!probe.unread(), "{path}: initial state");
        assert_eq!(probe.dir_state(path), state, "{path}: state");
        assert_eq!(probe.unread(), unread, "{path}: state probe");

        let probe = DetectionProbeContext::new(&inner);
        assert_eq!(probe.is_directory(path), directory, "{path}: directory");
        assert_eq!(probe.unread(), unread, "{path}: boolean probe");
        assert!(probe.is_directory("dir"));
        assert_eq!(probe.unread(), unread, "{path}: later known probe");
    }
}
