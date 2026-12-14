use project_fake::session::{remove_pending, restore_source, Listing, RecordingSync};
use shared::test_support::TempDir;
use std::path::Path;
use tool_protocol::{contracts, FreshSync, FreshSyncError};

#[test]
fn listing_checks_exact_membership() {
    for names in [&[][..], &["node", "explore"]] {
        contracts::tool_listing(&Listing(names), names);
    }
}

#[test]
fn sync_applies_each_edit() {
    let edits = std::sync::Mutex::new(Vec::new());
    let sync = RecordingSync::new(|path| {
        edits.lock().unwrap().push(path.to_owned());
        Ok(path.components().count())
    });
    assert!(sync.roots.lock().unwrap().is_empty());
    for root in [Path::new("/fixture"), Path::new("/other/root")] {
        contracts::fresh_sync::immediate(&sync, root, Ok(root.components().count()));
    }
    assert_eq!(edits.lock().unwrap().len(), 6);
    assert_eq!(*sync.roots.lock().unwrap(), *edits.lock().unwrap());
}

#[test]
fn failed_edits_are_recorded() {
    let sync = RecordingSync::new(|root| Err(FreshSyncError::Failed(root.display().to_string())));
    let root = Path::new("/missing");
    contracts::fresh_sync::immediate(&sync, root, Err(FreshSyncError::Failed("/missing".into())));
    assert_eq!(*sync.roots.lock().unwrap(), [root, root, root]);
}

#[test]
fn pending_file_is_removed() {
    let dir = TempDir::new("pending");
    let file = dir.join("pending.rs");
    std::fs::write(&file, "").unwrap();
    let sync = RecordingSync::new(remove_pending);
    assert_eq!(sync.sync_now(&dir), Ok(1));
    assert!(!file.exists());
    assert!(matches!(sync.sync_now(&dir), Err(FreshSyncError::Failed(_))));
}

#[test]
fn source_edits_are_optional() {
    let dir = TempDir::new("restore");
    for catches_up in [false, true] {
        std::fs::write(dir.join("a.rs"), "changed").unwrap();
        let sync = RecordingSync::new(restore_source("a.rs", "indexed", catches_up));
        contracts::fresh_sync::immediate(&sync, &dir, Ok(1));
        let text = std::fs::read_to_string(dir.join("a.rs")).unwrap();
        assert_eq!(text, if catches_up { "indexed" } else { "changed" });
    }
    let sync = RecordingSync::new(restore_source("missing/a.rs", "", true));
    assert!(matches!(sync.sync_now(&dir), Err(FreshSyncError::Failed(_))));
}
