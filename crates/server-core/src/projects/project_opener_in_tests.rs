// codechi:test zit
use super::{FakeProject, ProjectHandle, ProjectOpenerIn};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[test]
fn an_opener_in_is_callable_from_another_thread_with_the_folder_name() {
    let opener: ProjectOpenerIn = Arc::new(|root: &Path, name: &str| {
        Ok(Arc::new(FakeProject { root: root.join(name) }) as Arc<dyn ProjectHandle>)
    });
    let root = std::thread::spawn(move || {
        opener(Path::new("/x"), ".ccting-x").unwrap().root().to_path_buf()
    })
    .join()
    .unwrap();
    assert_eq!(root, PathBuf::from("/x/.ccting-x"));
}
