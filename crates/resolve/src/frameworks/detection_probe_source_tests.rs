// codechi:test zut
use super::detection_probe_context::DetectionProbeContext;
use ::resolve_base::context::{ColdContext, ResolutionContext};
use ::resolve_base::test_support::DirectorySource;
use ::shared::DirState;
use std::path::Path;
use std::sync::Arc;

#[test]
fn raw_dir_state_records_sticky_unread() {
    let inner = ColdContext::with_source(Path::new("/project"), &[], &[], &[], &[], Arc::new(DirectorySource::default()));
    for (path, state, unread) in [
        ("dir", DirState::Dir, false),
        ("missing", DirState::NotDir, false),
        ("unread", DirState::NotRead, true),
    ] {
        let probe = DetectionProbeContext::new(&inner);
        let source = probe.file_source().unwrap();
        assert_eq!(source.dir_state(Path::new(path)), state, "{path}");
        assert_eq!(probe.unread(), unread, "{path}");
        assert_eq!(source.dir_state(Path::new("dir")), DirState::Dir);
        assert_eq!(probe.unread(), unread, "{path}: later known probe");
    }
}

#[test]
fn raw_is_dir_records_sticky_unread() {
    let inner = ColdContext::with_source(Path::new("/project"), &[], &[], &[], &[], Arc::new(DirectorySource::default()));
    for (path, directory, unread) in [
        ("dir", true, false),
        ("missing", false, false),
        ("unread", false, true),
    ] {
        let probe = DetectionProbeContext::new(&inner);
        let source = probe.file_source().unwrap();
        assert_eq!(source.is_dir(Path::new(path)), directory, "{path}");
        assert_eq!(probe.unread(), unread, "{path}");
        assert!(source.is_dir(Path::new("dir")));
        assert_eq!(probe.unread(), unread, "{path}: later known probe");
    }
}
