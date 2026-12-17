use source_api::{contracts, SourceRead};
use source_memory::MemorySource;
use std::path::Path;

const ROOT: &str = "/project";

fn project() -> MemorySource {
    let mut tree = MemorySource::default();
    for &(name, bytes) in contracts::PROJECT {
        tree.insert(Path::new(ROOT).join(name), bytes, 123);
    }
    tree
}

#[test]
fn reads() {
    let mut tree = MemorySource::default();
    for (name, bytes) in contracts::read_files() {
        tree.insert(Path::new(ROOT).join(name), bytes, 123);
    }
    contracts::reads(&tree, Path::new(ROOT));
}

#[test]
fn settings() {
    contracts::settings(&project(), Path::new(ROOT), shared_model::DEFAULT_INDEX_FOLDER);
}

#[test]
fn languages() {
    contracts::languages(&project(), Path::new(ROOT));
}

#[test]
fn discovery() {
    contracts::discovery(&project(), Path::new(ROOT));
}

#[test]
fn replace_file() {
    let mut tree = project();
    let path = Path::new("/project/src/main.rs");
    assert_eq!(tree.stat(path).unwrap().modified_at, 123);
    tree.insert(path, b"new", 456);
    let read = tree.read_bounded_source(path).unwrap();
    assert_eq!(read.stat.modified_at, 456);
    assert_eq!(read.bytes.as_deref(), Some(b"new".as_slice()));
}

#[test]
fn scope() {
    contracts::scope(&project(), Path::new(ROOT));
}

#[test]
fn edit_settings() {
    contracts::edit_settings(&mut project(), Path::new(ROOT));
}

#[test]
fn ignores() {
    contracts::ignores(&project(), Path::new(ROOT));
}

#[test]
fn repositories() {
    let mut tree = project();
    for repo in contracts::REPOS {
        let path = Path::new(ROOT).join(repo);
        tree.insert(path.join(".git/HEAD"), b"ref: refs/heads/main", 123);
        tree.insert(path.join("a.rs"), b"", 123);
    }
    contracts::repositories(&tree, Path::new(ROOT));
}

#[test]
fn suggestion_limit() {
    let mut tree = project();
    let root = Path::new(ROOT);
    tree.insert(root.join(".git/HEAD"), b"ref: refs/heads/main", 123);
    for n in 0..101 {
        tree.insert(
            root.join(format!("hidden/pkg{n}/.git/HEAD")),
            b"ref: refs/heads/main",
            123,
        );
    }
    contracts::suggestion_limit(&tree, root);
}

#[test]
fn rules() {
    let mut tree = MemorySource::default();
    let root = Path::new(ROOT);
    for &(name, bytes) in contracts::RULES {
        tree.insert(root.join(name), bytes, 123);
    }
    contracts::rules(&tree, root);
}

#[test]
fn git_tree() {
    let mut tree = MemorySource::default();
    let root = Path::new(ROOT);
    for &(name, bytes) in contracts::GIT_TREE {
        tree.insert(root.join(name), bytes, 123);
    }
    for repo in ["", "hidden/pkg"] {
        tree.insert(root.join(repo).join(".git/HEAD"), b"ref: refs/heads/main", 123);
    }
    for name in contracts::TRACKED {
        tree.track(root.join(name));
    }
    contracts::git_tree(&tree, root);
}

#[test]
fn links() {
    let mut tree = MemorySource::default();
    let root = Path::new(ROOT);
    tree.insert(root.join("real.rs"), b"target", 123);
    for (name, target) in contracts::LINKS {
        tree.symlink(root.join(name), root.join(target));
    }
    tree.insert("/outside/secret", b"outside", 123);
    tree.symlink(root.join("escape.txt"), "/outside/secret");
    contracts::links(&tree, root);
}

#[test]
fn cyclic_links_fail() {
    let mut tree = MemorySource::default();
    tree.symlink("/a", "/b");
    assert_eq!(tree.stat(Path::new("/a")).unwrap_err().kind(), std::io::ErrorKind::NotFound);
    tree.symlink("/b", "/a");
    assert_eq!(tree.stat(Path::new("/a")).unwrap_err().to_string(), "symbolic link loop");
}

#[test]
fn invalid_spelling() {
    let tree = MemorySource::default();
    assert_eq!(tree.stat(Path::new("src/bad\0path")).unwrap_err().kind(), std::io::ErrorKind::InvalidInput);
}
