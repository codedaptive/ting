// codechi:test zut
use serde_json::json;
use crate::QueuedJob;

#[test]
fn queued_job_keeps_its_folder_apart_from_its_root_and_omits_the_default() {
    let rows = [
        (json!({"kind":"sync", "root":"/target", "folder":"cg-alt"}), Some("cg-alt")),
        (json!({"kind":"sync", "root":"/target", "folder":null}), None),
        (json!({"kind":"sync", "root":"/target"}), None),
    ];
    for (payload, folder) in rows {
        let job: QueuedJob = serde_json::from_value(payload.clone()).unwrap();
        assert_eq!((job.root.as_str(), job.folder.as_deref()), ("/target", folder), "{payload}");
        let written = serde_json::to_value(job).unwrap();
        assert_eq!(written.get("folder").and_then(|f| f.as_str()), folder, "{payload}");
        assert_eq!(written.get("folder").is_some(), folder.is_some(), "{payload}: None leaves no key");
    }
}
