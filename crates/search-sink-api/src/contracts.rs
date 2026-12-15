//! Common observations for every search sink, including sinks with optional stamp support.
use crate::SearchSink;
use std::path::Path;

/// A fresh sink accepts a rebuild, two batches and disposal. A durable sink must expose
/// committed stamps only. A recorder can remember the plain stamp without keeping a sidecar.
pub fn check(sink: &mut dyn SearchSink, db: &Path, durable: bool, records_plain: bool, progress: &mut dyn FnMut()) {
    assert_eq!(sink.keeps_stamp(), durable);
    assert_eq!(sink.stamped().unwrap(), None);
    assert_eq!(sink.stamped_content_revision().unwrap(), None);
    sink.rebuild(&[]).unwrap();
    sink.rebuild_with_progress(&[], progress).unwrap();
    sink.begin().unwrap();
    sink.replace_file("x.rs", &[]).unwrap();
    sink.remove_file("x.rs").unwrap();
    sink.stamp_content_revision(17).unwrap();
    assert_eq!(sink.stamped_content_revision().unwrap(), None);
    sink.commit().unwrap();
    assert_eq!(sink.stamped_content_revision().unwrap(), durable.then_some(17));
    assert_eq!(sink.stamped().unwrap(), durable.then_some(17));
    sink.begin().unwrap();
    sink.stamp(23).unwrap();
    if durable {
        assert_eq!(sink.stamped().unwrap(), Some(17));
    }
    sink.commit().unwrap();
    assert_eq!(sink.stamped().unwrap(), records_plain.then_some(23));
    assert_eq!(sink.stamped_content_revision().unwrap(), None);
    sink.discard(db).unwrap();
    if durable {
        assert_eq!(sink.stamped().unwrap(), None);
    }
}
