use source_api::contracts;
use source_files::DiskSource;
use shared::test_repo::git;
use std::fs;
use tempfile::TempDir;

fn tree(files: &[(&str, &[u8])]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (name, bytes) in files {
        let path = dir.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    dir
}

#[test]
fn reads() {
    let files = contracts::read_files();
    let dir = tree(&files.each_ref().map(|(name, bytes)| (*name, bytes.as_slice())));
    contracts::reads(&DiskSource, dir.path());
}

#[test]
fn settings() {
    contracts::settings(&DiskSource, tree(contracts::PROJECT).path(), &source_files::env_index_folder());
}

#[test]
fn languages() {
    contracts::languages(&DiskSource, tree(contracts::PROJECT).path());
}

#[test]
fn discovery() {
    contracts::discovery(&DiskSource, tree(contracts::PROJECT).path());
}

#[test]
fn scope() {
    contracts::scope(&DiskSource, tree(contracts::PROJECT).path());
}

#[test]
fn edit_settings() {
    contracts::edit_settings(&mut DiskSource, tree(contracts::PROJECT).path());
}

#[test]
fn ignores() {
    contracts::ignores(&DiskSource, tree(contracts::PROJECT).path());
}

#[test]
fn repositories() {
    let dir = tree(contracts::PROJECT);
    for repo in contracts::REPOS {
        let path = dir.path().join(repo);
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("a.rs"), "").unwrap();
        git(&path, &["init", "-q"]);
    }
    contracts::repositories(&DiskSource, dir.path());
}

#[test]
fn suggestion_limit() {
    let dir = tree(contracts::PROJECT);
    git(dir.path(), &["init", "-q"]);
    for n in 0..101 {
        let repo = dir.path().join(format!("hidden/pkg{n}/.git"));
        fs::create_dir_all(&repo).unwrap();
        fs::write(repo.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    }
    contracts::suggestion_limit(&DiskSource, dir.path());
}

#[test]
fn rules() {
    contracts::rules(&DiskSource, tree(contracts::RULES).path());
}

#[test]
fn git_tree() {
    let dir = tree(contracts::GIT_TREE);
    let root = dir.path();
    git(root, &["init", "-q"]);
    git(&root.join("hidden/pkg"), &["init", "-q"]);
    for name in contracts::TRACKED {
        git(root, &["add", "-f", name]);
    }
    contracts::git_tree(&DiskSource, root);
}

#[cfg(unix)]
#[test]
fn links() {
    let dir = tree(&[("real.rs", b"target")]);
    for (name, target) in contracts::LINKS {
        std::os::unix::fs::symlink(target, dir.path().join(name)).unwrap();
    }
    let outside = tree(&[("secret", b"outside")]);
    std::os::unix::fs::symlink(outside.path().join("secret"), dir.path().join("escape.txt")).unwrap();
    contracts::links(&DiskSource, dir.path());
}
