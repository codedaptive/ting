use super::*;

pub(super) fn zit_dirty_tracked_deleted_and_untracked_files_match_footer() {
    let repo = Repo::new();
    repo.write("modified.txt", "old\n");
    repo.write("deleted.txt", "old\n");
    let head = repo.commit();
    repo.write("modified.txt", "hello\n");
    std::fs::remove_file(repo.0.join("deleted.txt")).unwrap();
    repo.write("added.txt", "world\n");
    // Input: added.txt\0cc628ccd10742baea8241c5924df992b5c019f71\ndeleted.txt\00000000000000000000000000000000000000000\nmodified.txt\0ce013625030ba8dba906f756967f9e9ca394464a\n
    assert_eq!(footer(&repo.0), format!("Checkpoint: head={head} dirty=52bdf03c99e0e46b0fddbef85ece2b47af63a14cfb6606820d36ba699b7936a5 pending=0 fresh=yes"));
}

pub(super) fn zit_subproject_hashes_only_top_relative_paths() {
    let repo = Repo::new();
    std::fs::create_dir(repo.0.join("sub")).unwrap();
    repo.write("sub/tracked.txt", "old\n");
    repo.write("outside.txt", "old\n");
    let head = repo.commit();
    repo.write("sub/tracked.txt", "hello\n");
    repo.write("outside.txt", "world\n");
    // Input: sub/tracked.txt\0ce013625030ba8dba906f756967f9e9ca394464a\n
    assert_eq!(footer(&repo.0.join("sub")), format!("Checkpoint: head={head} dirty=f95537113720031806b419746f77b7d99c167f7244a404dcbe1da2706f0e855b pending=0 fresh=yes"));
}

pub(super) fn zit_a_repository_whose_folder_name_ends_in_a_space_hashes_its_changes() {
    let repo = Repo::with_suffix(" ");
    repo.write("space.txt", "old\n");
    let head = repo.commit();
    repo.write("space.txt", "hello\n");
    // Input: space.txt\0ce013625030ba8dba906f756967f9e9ca394464a\n
    assert_eq!(footer(&repo.0), format!("Checkpoint: head={head} dirty=9d46111f0f5d3d231d5be2dbc846873a5a28feb4de38960106dcfb76d205703c pending=0 fresh=yes"));
}

#[cfg(unix)]
pub(super) fn zit_a_root_reached_through_an_in_repo_symlink_hashes_the_real_paths() {
    let repo = Repo::new();
    std::fs::create_dir(repo.0.join("sub")).unwrap();
    repo.write("sub/x.rs", "old\n");
    std::os::unix::fs::symlink("sub", repo.0.join("alias")).unwrap();
    let head = repo.commit();
    repo.write("sub/x.rs", "hello\n");
    // Input: sub/x.rs\0ce013625030ba8dba906f756967f9e9ca394464a\n
    assert_eq!(footer(&repo.0.join("alias")), format!("Checkpoint: head={head} dirty=3417e47ac4a6c270347d5541dc71de3c8b7eb42a1c9a9377de95b814f63bae0d pending=0 fresh=yes"));
}

#[cfg(unix)]
pub(super) fn zit_a_root_spelled_through_a_link_to_the_top_hashes_as_the_top() {
    let repo = Repo::new();
    repo.write("top.txt", "old\n");
    let head = repo.commit();
    repo.write("top.txt", "world\n");
    let link_path = repo.0.with_extension("link");
    std::os::unix::fs::symlink(&repo.0, &link_path).unwrap();
    let link = Link(link_path);
    // Input: top.txt\0cc628ccd10742baea8241c5924df992b5c019f71\n
    assert_eq!(footer(&link.0), format!("Checkpoint: head={head} dirty=d6b6605db922c150772293f6b3e83952126cc3ae74bfbda3f052590f030faafa pending=0 fresh=yes"));
}
