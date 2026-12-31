// codechi:test zit

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ::repo_state::{has_no_chain, GitVcs, OwnLayerFileSource, OwnedLayerFileSource, Revision, Vcs};
use ::shared::{FileSource, HeldPaths, RevisionFileSource};
use ::source_files::DiskFileSource;

use crate::support::{git, temp_tree, write, TempTree};

fn fixture(name: &str) -> (TempTree, PathBuf) {
    let tree = temp_tree(name);
    let root = tree.root.join("main");
    write(&root, "inside/a.rs", "pub fn original_inside() {}\n");
    write(&root, "outside/b.rs", "pub fn main_outside() {}\n");
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "base"]);
    (tree, root)
}

fn assert_reads(source: &dyn FileSource, root: &Path, cases: &[(&str, &[u8])]) {
    for (path, expected) in cases {
        assert_eq!(source.read_file(&root.join(path), 1024).unwrap().bytes.as_deref(), Some(*expected), "{path}");
    }
}

#[test]
fn zit_git_sparse_checkout_reads_left_out_paths_from_head() {
    let (_tree, root) = fixture("own-source-plain");
    git(&root, &["config", "ccvcslib.trunk", "main"]);
    git(&root, &["checkout", "-q", "-b", "feature"]);
    git(&root, &["config", "branch.feature.ccvcslibparent", "main"]);
    write(&root, "outside/new.rs", "pub fn feature_new() {}\n");
    write(&root, "outside/b.rs", "pub fn feature_outside() {}\n");
    git(&root, &["add", "outside/new.rs", "outside/b.rs"]);
    git(&root, &["commit", "-q", "-m", "feature outside"]);
    git(&root, &["sparse-checkout", "set", "--cone", "inside"]);
    write(&root, "inside/a.rs", "pub fn dirty_inside() {}\n");
    assert!(!root.join("outside/b.rs").exists());
    assert!(!root.join("outside/new.rs").exists());
    write(&root, "outside/stray.rs", "unheld stray\n");
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use std::os::unix::ffi::OsStringExt;
        let name = std::ffi::OsString::from_vec(b"\xffstray.rs".to_vec());
        std::fs::write(root.join("outside").join(&name), b"unheld stray").unwrap();
        std::fs::write(root.join("inside").join(&name), b"held stray").unwrap();
    }

    let vcs = GitVcs::default();
    assert_eq!(has_no_chain(&vcs, &root).unwrap(), false);
    for _ in 0..2 {
        let head = vcs.revision(&root).unwrap();
        let commit = RevisionFileSource::new(
            &vcs, &root, Some(&head), Some(HeldPaths { source: &DiskFileSource, is_held: &|_: &str| false }),
        );
        let source = OwnLayerFileSource::new(&vcs, &root, Arc::new(DiskFileSource), Arc::new(commit));
        assert_reads(&source, &root, &[
            ("inside/a.rs", b"pub fn dirty_inside() {}\n"),
            ("outside/b.rs", b"pub fn feature_outside() {}\n"),
            ("outside/new.rs", b"pub fn feature_new() {}\n"),
        ]);
        let entries = source.list_directory(&root).unwrap().entries;
        for name in ["inside", "outside"] {
            assert!(entries.iter().any(|entry| entry.name == name), "missing {name}");
        }
        let outside = root.join("outside");
        assert!(source.is_dir(&outside));
        assert!(source.exists(&outside.join("b.rs")));
        let listing = source.list_directory(&outside).unwrap();
        let names: Vec<String> = listing.entries.into_iter().map(|entry| entry.name).collect();
        assert_eq!(names, ["b.rs", "new.rs"]);
        assert!(listing.unnamed.is_empty());
        assert!(source.unnamed_paths(&outside).unwrap().is_empty());
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            use std::os::unix::ffi::OsStringExt;
            let inside = root.join("inside");
            let unnamed = source.list_directory(&inside).unwrap().unnamed;
            assert_eq!(unnamed.len(), 1);
            assert_eq!(unnamed[0].lossy_name, "�stray.rs");
            let paths = source.unnamed_paths(&inside).unwrap();
            assert_eq!(paths.len(), 1);
            assert_eq!(paths[0].0.lossy_name, "�stray.rs");
            assert_eq!(paths[0].1, inside.join(std::ffi::OsString::from_vec(b"\xffstray.rs".to_vec())));
        }
    }
}

#[test]
fn zit_owned_source_reads_the_new_head_after_a_commit_outside_the_cone() {
    let (_tree, root) = fixture("owned-source-head");
    git(&root, &["config", "ccvcslib.trunk", "main"]);
    git(&root, &["checkout", "-q", "-b", "feature"]);
    git(&root, &["config", "branch.feature.ccvcslibparent", "main"]);
    write(&root, "outside/b.rs", "pub fn feature_outside() {}\n");
    git(&root, &["add", "outside/b.rs"]);
    git(&root, &["commit", "-q", "-m", "feature outside"]);
    git(&root, &["sparse-checkout", "set", "--cone", "inside"]);
    write(&root, "inside/a.rs", "pub fn dirty_inside() {}\n");
    assert!(!root.join("outside/b.rs").exists());

    let vcs = Arc::new(GitVcs::default());
    assert_eq!(has_no_chain(&*vcs, &root).unwrap(), false);
    let commit_git = vcs.clone();
    let commit_root = root.clone();
    let commit = move |head: Option<&Revision>, read: &mut dyn FnMut(&dyn FileSource)| {
        read(&RevisionFileSource::new(
            &*commit_git, &commit_root, head,
            Some(HeldPaths { source: &DiskFileSource, is_held: &|_: &str| false }),
        ));
    };
    let source = OwnedLayerFileSource::new(vcs.clone(), root.clone(), Arc::new(DiskFileSource), Arc::new(commit));
    fn needs_send_sync<T: Send + Sync + 'static>() {}
    needs_send_sync::<OwnedLayerFileSource>();
    assert_reads(&source, &root, &[
        ("outside/b.rs", b"pub fn feature_outside() {}\n"),
        ("inside/a.rs", b"pub fn dirty_inside() {}\n"),
    ]);

    write(&root, "outside/b.rs", "pub fn updated_outside() {}\n");
    write(&root, "outside/added.rs", "pub fn added_outside() {}\n");
    git(&root, &["add", "--sparse", "outside/b.rs", "outside/added.rs"]);
    git(&root, &["commit", "-q", "-m", "update outside"]);
    git(&root, &["sparse-checkout", "reapply"]);
    assert!(!root.join("outside/b.rs").exists());
    assert!(!root.join("outside/added.rs").exists());
    assert_reads(&source, &root, &[
        ("outside/b.rs", b"pub fn updated_outside() {}\n"),
        ("outside/added.rs", b"pub fn added_outside() {}\n"),
        ("inside/a.rs", b"pub fn dirty_inside() {}\n"),
    ]);
    let names: Vec<String> = source.list_directory(&root.join("outside")).unwrap().entries
        .into_iter().map(|entry| entry.name).collect();
    assert_eq!(names, ["added.rs", "b.rs"]);
}

#[test]
fn zit_wuji_folder_reads_a_file_committed_outside_the_cone_at_its_head() {
    let (tree, main) = fixture("own-source-worktree");
    git(&main, &["config", "ccvcslib.trunk", "main"]);
    let root = tree.root.join("layer");
    git(&main, &["worktree", "add", "-q", "-b", "layer", root.to_str().unwrap(), "main"]);
    git(&main, &["config", "branch.layer.ccvcslibparent", "main"]);
    git(&root, &["sparse-checkout", "set", "--cone", "inside"]);
    write(&root, "outside/new.rs", "pub fn layer_new() {}\n");
    write(&root, "outside/b.rs", "pub fn layer_outside() {}\n");
    git(&root, &["add", "--sparse", "outside/new.rs", "outside/b.rs"]);
    git(&root, &["commit", "-q", "-m", "layer outside"]);
    git(&root, &["sparse-checkout", "reapply"]);
    assert!(!root.join("outside/new.rs").exists());
    assert!(!root.join("outside/b.rs").exists());
    assert_eq!(std::fs::read(main.join("outside/b.rs")).unwrap(), b"pub fn main_outside() {}\n");
    write(&root, "inside/a.rs", "pub fn layer_dirty_inside() {}\n");

    let vcs = GitVcs::default();
    assert_eq!(has_no_chain(&vcs, &root).unwrap(), false);
    for _ in 0..2 {
        let head = vcs.revision(&root).unwrap();
        let commit = RevisionFileSource::new(
            &vcs, &root, Some(&head), Some(HeldPaths { source: &DiskFileSource, is_held: &|_: &str| false }),
        );
        let source = OwnLayerFileSource::new(&vcs, &root, Arc::new(DiskFileSource), Arc::new(commit));
        assert_reads(&source, &root, &[
            ("outside/new.rs", b"pub fn layer_new() {}\n"),
            ("outside/b.rs", b"pub fn layer_outside() {}\n"),
            ("inside/a.rs", b"pub fn layer_dirty_inside() {}\n"),
        ]);
    }
}
