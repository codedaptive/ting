use source_files::DiskSource;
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
    let files = source_contract::read_files();
    let dir = tree(&files.each_ref().map(|(name, bytes)| (*name, bytes.as_slice())));
    source_contract::reads(&DiskSource, dir.path());
    let path = dir.path().join("binary");
    let stat = source_files::stat_of(&fs::metadata(&path).unwrap(), 99);
    assert_eq!(stat.size, 99);
    assert_eq!(
        stat.modified_at,
        source_files::read_bounded_source(&path).unwrap().stat.modified_at
    );
}

#[test]
fn settings() {
    source_contract::settings(&DiskSource, tree(source_contract::PROJECT).path());
}

#[test]
fn languages() {
    source_contract::languages(&DiskSource, tree(source_contract::PROJECT).path());
}

#[test]
fn discovery() {
    source_contract::discovery(&DiskSource, tree(source_contract::PROJECT).path());
}

#[test]
fn scope() {
    source_contract::scope(&DiskSource, tree(source_contract::PROJECT).path());
}

#[test]
fn edit_settings() {
    source_contract::edit_settings(&mut DiskSource, tree(source_contract::PROJECT).path());
}

#[test]
fn ignores() {
    source_contract::ignores(&DiskSource, tree(source_contract::PROJECT).path());
}

#[test]
fn repositories() {
    let dir = tree(source_contract::PROJECT);
    for repo in source_contract::REPOS {
        let path = dir.path().join(repo);
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("a.rs"), "").unwrap();
        assert!(std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(path)
            .status()
            .unwrap()
            .success());
    }
    source_contract::repositories(&DiskSource, dir.path());
}

#[test]
fn suggestion_limit() {
    let dir = tree(source_contract::PROJECT);
    assert!(std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(dir.path())
        .status()
        .unwrap()
        .success());
    for n in 0..101 {
        let repo = dir.path().join(format!("hidden/pkg{n}/.git"));
        fs::create_dir_all(&repo).unwrap();
        fs::write(repo.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    }
    source_contract::suggestion_limit(&DiskSource, dir.path());
}
