// codechi:test zit
use super::{FakeProject, OpenProject};
use std::sync::Arc;
use std::time::Instant;

#[test]
fn a_row_holds_its_root_folder_and_handle() {
    let row = OpenProject {
        root: "/r".into(),
        folder: Some(".ccting-x".into()),
        stamp: None,
        handle: Arc::new(FakeProject { root: "/r".into() }),
        used_at: Instant::now(),
        pinned: false,
        hook_pending: false,
    };
    assert_eq!(row.handle.root(), row.root.as_path());
    assert_eq!(row.folder.as_deref(), Some(".ccting-x"));
}
