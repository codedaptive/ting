use server_builder_fake::RecordingBuilder;
use server_host_session::builder::BuilderFreshSync;
use std::path::Path;
use std::sync::Arc;
use tool_protocol::{FreshSync, PathsSync};

#[test]
fn new_in_asks_every_builder_call_in_its_folder() {
    for folder in [Some(".custom".to_owned()), None] {
        let mut fake = RecordingBuilder::default();
        fake.answer = Some(Ok(None));
        fake.paths = Some(Ok(PathsSync { accepted: vec![], refused: vec![], changed: 0 }));
        let builder = Arc::new(fake);
        let handle = BuilderFreshSync::new_in(builder.clone(), folder.clone());
        let root = Path::new("/r");
        handle.hold(root);
        assert_eq!(handle.sync_now(root), Ok(0));
        assert!(handle.sync_paths(root, &["a.rs".to_string()]).is_ok());
        assert_eq!(*builder.holds.lock().unwrap(), [(root.into(), root.into(), folder.clone())]);
        assert_eq!(*builder.asked_in.lock().unwrap(), [
            ("sync_in", root.into(), folder.clone()), ("sync_paths_in", root.into(), folder)
        ]);
    }
}
