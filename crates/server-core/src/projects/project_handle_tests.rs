// codechi:test zit
use super::{FakeProject, ProjectHandle};
use std::path::Path;
use std::sync::Arc;

#[test]
fn a_handle_is_shareable_across_threads_as_a_trait_object() {
    let handle: Arc<dyn ProjectHandle> = Arc::new(FakeProject { root: "/r".into() });
    let other = handle.clone();
    let root = std::thread::spawn(move || other.root().to_path_buf())
        .join()
        .unwrap();
    assert_eq!(root, Path::new("/r"));
}
