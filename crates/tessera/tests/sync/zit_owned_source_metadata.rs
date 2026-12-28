// codechi:test zit

use std::path::{Path, PathBuf, MAIN_SEPARATOR};
use std::sync::Arc;

use ::repo_state::{held_in_folder, GitVcs, HeldVerdict, OwnedLayerFileSource, Revision, Vcs};
use ::shared::{EntryKind, FileSource, FileSourceError, HeldPaths, RevisionFileSource};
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
    git(&root, &["config", "ccvcslib.trunk", "main"]);
    (tree, root)
}

fn check_rows(name: &str, tree: &TempTree, folder: &Path, expected: &[u8]) {
    let alias = tree.root.join(format!("alias-{name}"));
    #[cfg(unix)]
    std::os::unix::fs::symlink(folder, &alias).unwrap();
    #[cfg(windows)]
    std::os::windows::fs::symlink_dir(folder, &alias).unwrap();

    let mut failures = Vec::new();
    for (root_name, root, path_name, path_root, expect_not_found) in [
        ("canonical", folder, "canonical", folder, false),
        ("canonical", folder, "alias", alias.as_path(), true),
        ("alias", alias.as_path(), "canonical", folder, false),
        ("alias", alias.as_path(), "alias", alias.as_path(), false),
    ] {
        let vcs = Arc::new(GitVcs::default());
        let head = vcs.revision(root).unwrap();
        let commit_git = vcs.clone();
        let commit_root = root.to_path_buf();
        let commit = move |head: Option<&Revision>, read: &mut dyn FnMut(&dyn FileSource)| {
            read(&RevisionFileSource::new(
                &*commit_git, &commit_root, head,
                Some(HeldPaths { source: &DiskFileSource, is_held: &|_: &str| false }),
            ));
        };
        let source = OwnedLayerFileSource::new(
            vcs.clone(), root.to_path_buf(), Arc::new(DiskFileSource), Arc::new(commit),
        );
        let direct = RevisionFileSource::new(
            &*vcs, root, Some(&head), Some(HeldPaths { source: &DiskFileSource, is_held: &|_: &str| false }),
        );
        let path = path_root.join("outside/b.rs");
        macro_rules! check {
            ($path:expr, $operation:expr, $actual:expr, $reference:expr, $valid:expr) => {{
                let given: &Path = $path;
                let actual = &$actual;
                let reference = &$reference;
                let valid = $valid;
                eprintln!("fixture={name} R={root_name}({root:?}) path_form={path_name} path={given:?} operation={} result={actual:?} direct={reference:?}", $operation);
                if !valid(actual) || (expect_not_found && !valid(reference)) {
                    let mut diagnosis = Vec::new();
                    match given.strip_prefix(root) {
                        Err(error) => diagnosis.push(format!("(a) strip_prefix failed: {error:?}")),
                        Ok(rel) => {
                            let rel = rel.to_string_lossy().replace(MAIN_SEPARATOR, "/");
                            let verdict = held_in_folder(&*vcs, root)(&rel);
                            if verdict != HeldVerdict::NotHeld {
                                diagnosis.push(format!("(b) held verdict: {verdict:?}"));
                            }
                        }
                    }
                    if !valid(reference) {
                        diagnosis.push(format!("(c) direct: {reference:?}"));
                    }
                    failures.push(format!("fixture={name} R={root_name}({root:?}) path_form={path_name} path={given:?} operation={} result={actual:?} {}", $operation, diagnosis.join(" ")));
                }
            }};
        }
        if expect_not_found {
            let not_found = |result: &Result<(), FileSourceError>| matches!(result, Err(FileSourceError::NotFound));
            check!(&path, "symlink_metadata", source.symlink_metadata(&path).map(|_| ()), direct.symlink_metadata(&path).map(|_| ()), not_found);
            check!(&path, "metadata", source.metadata(&path).map(|_| ()), direct.metadata(&path).map(|_| ()), not_found);
            check!(&path, "canonicalize(file)", source.canonicalize(&path).map(|_| ()), direct.canonicalize(&path).map(|_| ()), not_found);
            continue;
        }
        let metadata_ok = |result: &Result<::shared::FileMetadata, FileSourceError>| {
            result.as_ref().is_ok_and(|m| m.kind == EntryKind::File && m.size == expected.len() as u64)
        };
        check!(&path, "symlink_metadata", source.symlink_metadata(&path), direct.symlink_metadata(&path), metadata_ok);
        check!(&path, "metadata", source.metadata(&path), direct.metadata(&path), metadata_ok);
        let canonical_ok = |result: &Result<PathBuf, FileSourceError>| result.is_ok();
        let real_root = source.canonicalize(path_root);
        let real = source.canonicalize(&path);
        check!(path_root, "canonicalize(root)", real_root, direct.canonicalize(path_root), canonical_ok);
        check!(&path, "canonicalize(file)", real, direct.canonicalize(&path), canonical_ok);
        if let (Ok(real_root), Ok(real)) = (&real_root, &real) {
            let direct_root = direct.canonicalize(path_root);
            let direct_real = direct.canonicalize(&path);
            check!(real.as_path(), "starts_with(real_root)", Ok::<bool, FileSourceError>(real.starts_with(real_root)),
                direct_real.and_then(|p| direct_root.map(|r| p.starts_with(r))),
                |result: &Result<bool, FileSourceError>| matches!(result, Ok(true)));
            check!(real.as_path(), "symlink_metadata(real)", source.symlink_metadata(real), direct.symlink_metadata(real), metadata_ok);
            check!(real.as_path(), "metadata(real)", source.metadata(real), direct.metadata(real), metadata_ok);
            check!(real.as_path(), "read_file(real)", source.read_file(real, u64::MAX), direct.read_file(real, u64::MAX),
                |result: &Result<::shared::FileRead, FileSourceError>| result.as_ref().is_ok_and(|r| r.bytes.as_deref() == Some(expected)));
        } else {
            eprintln!("fixture={name} R={root_name}({root:?}) path_form={path_name} path={path:?} explore checks skipped: canonicalization failed");
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn zit_owned_source_answers_metadata_outside_the_cone_on_a_git_sparse_layer() {
    let (tree, root) = fixture("owned-metadata-git");
    git(&root, &["checkout", "-q", "-b", "feature"]);
    git(&root, &["config", "branch.feature.ccvcslibparent", "main"]);
    let contents = "pub fn feature_outside() {}\n";
    write(&root, "outside/b.rs", contents);
    git(&root, &["add", "outside/b.rs"]);
    git(&root, &["commit", "-q", "-m", "feature outside"]);
    git(&root, &["sparse-checkout", "set", "--cone", "inside"]);
    assert!(!root.join("outside/b.rs").exists());
    check_rows("git", &tree, &root, contents.as_bytes());
}

#[test]
fn zit_owned_source_answers_metadata_outside_the_cone_on_a_wuji_folder() {
    let (tree, main) = fixture("owned-metadata-wuji");
    let root = tree.root.join("layer");
    git(&main, &["worktree", "add", "-q", "-b", "layer", root.to_str().unwrap(), "main"]);
    git(&main, &["config", "branch.layer.ccvcslibparent", "main"]);
    git(&root, &["sparse-checkout", "set", "--cone", "inside"]);
    let contents = "pub fn layer_outside() {}\n";
    write(&root, "outside/b.rs", contents);
    git(&root, &["add", "--sparse", "outside/b.rs"]);
    git(&root, &["commit", "-q", "-m", "layer outside"]);
    git(&root, &["sparse-checkout", "reapply"]);
    assert!(!root.join("outside/b.rs").exists());
    check_rows("wuji", &tree, &root, contents.as_bytes());
}
