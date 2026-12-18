// codechi:test zut
use super::{JobKind, QueuedJob};

#[test]
fn reads_legacy_cold_builds() {
    let row = r#"{"kind":"cold-build","root":"/a","size":"small"}"#;
    let job: QueuedJob = serde_json::from_str(row).unwrap();
    assert_eq!((job.kind, job.root.as_str()), (JobKind::ColdBuild, "/a"));
}
