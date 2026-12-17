// codechi:test zut
use super::RepoAnchor;
use std::path::PathBuf;

#[test]
fn is_a_plain_value_that_clones_and_compares() {
    let a = RepoAnchor {
        launch_dir: PathBuf::from("/r/src"),
        root: PathBuf::from("/r"),
        common_dir: Some(PathBuf::from("/r/.git")),
    };
    assert_eq!(a.clone(), a);
    assert_ne!(
        a,
        RepoAnchor {
            common_dir: None,
            ..a.clone()
        }
    );
}
