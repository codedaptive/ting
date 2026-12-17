// codechi:test zit
use super::{open_fake_project, ProjectOpener};
use std::path::Path;

#[test]
fn an_opener_is_callable_from_another_thread() {
    let opener: ProjectOpener = open_fake_project();
    let root = std::thread::spawn(move || opener(Path::new("/x")).unwrap().root().to_path_buf())
        .join()
        .unwrap();
    assert_eq!(root, Path::new("/x"));
}
