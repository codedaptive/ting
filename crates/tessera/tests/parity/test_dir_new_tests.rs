// codechi:test zit
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use crate::test_dir::TestDir;

#[test]
fn new_returns_a_canonical_path() {
    let dir = TestDir::new("canonical");
    assert_eq!(dir.path, dir.path.canonicalize().unwrap());
    assert!(dir
        .path
        .starts_with(std::env::temp_dir().canonicalize().unwrap()));
}

/// Hands out `candidates` in order. Running out fails the test instead of letting the allocator loop.
fn candidate_script(candidates: Vec<PathBuf>) -> impl FnMut() -> PathBuf {
    let mut candidates = candidates.into_iter();
    move || {
        candidates
            .next()
            .expect("the allocator asked for more candidates than the test offered")
    }
}

#[test]
fn occupied_directory_candidate_is_skipped_and_kept() {
    let root = TestDir::new("candidates");
    let occupied = root.path.join("occupied");
    let fresh = root.path.join("fresh");
    fs::create_dir(&occupied).expect("make the occupied folder");
    fs::write(occupied.join("keep.txt"), "user data").expect("write the occupied folder's file");

    let made = super::test_dir_new::create_with_candidates(candidate_script(vec![
        occupied.clone(),
        fresh.clone(),
    ]));

    assert_eq!(made.path, fresh);
    assert!(made.path.is_dir(), "the allocation creates its folder");
    drop(made);
    assert!(
        !fresh.exists(),
        "dropping the guard removes the folder it allocated"
    );
    assert_eq!(
        fs::read_to_string(occupied.join("keep.txt")).expect("the occupied folder's file survives"),
        "user data"
    );
}

#[test]
fn occupied_symlink_candidate_is_skipped_and_kept() {
    let root = TestDir::new("candidates");
    let target = root.path.join("target");
    let link = root.path.join("link");
    let fresh = root.path.join("fresh");
    fs::create_dir(&target).expect("make the link's target folder");
    fs::write(target.join("keep.txt"), "user data").expect("write the target folder's file");
    symlink(&target, &link).expect("make the occupying link");

    let made = super::test_dir_new::create_with_candidates(candidate_script(vec![
        link.clone(),
        fresh.clone(),
    ]));

    assert_eq!(made.path, fresh);
    assert!(made.path.is_dir(), "the allocation creates its folder");
    drop(made);
    assert!(
        !fresh.exists(),
        "dropping the guard removes the folder it allocated"
    );
    let link_meta = fs::symlink_metadata(&link).expect("the occupying link survives");
    assert!(link_meta.file_type().is_symlink());
    assert_eq!(
        fs::read_link(&link).expect("the link still points somewhere"),
        target
    );
    assert_eq!(
        fs::read_to_string(target.join("keep.txt")).expect("the link's target file survives"),
        "user data"
    );
}
