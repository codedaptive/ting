use source_api::SourceRead;
use source_memory::MemorySource;
use std::path::Path;

const ROOT: &str = "/project";

fn project() -> MemorySource {
    let mut tree = MemorySource::default();
    for &(name, bytes) in source_contract::PROJECT {
        tree.insert(Path::new(ROOT).join(name), bytes, 123);
    }
    tree
}

#[test]
fn reads() {
    let mut tree = MemorySource::default();
    for (name, bytes) in source_contract::read_files() {
        tree.insert(Path::new(ROOT).join(name), bytes, 123);
    }
    source_contract::reads(&tree, Path::new(ROOT));
}

#[test]
fn settings() {
    source_contract::settings(&project(), Path::new(ROOT));
}

#[test]
fn languages() {
    source_contract::languages(&project(), Path::new(ROOT));
}

#[test]
fn discovery() {
    source_contract::discovery(&project(), Path::new(ROOT));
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
    source_contract::scope(&project(), Path::new(ROOT));
}

#[test]
fn edit_settings() {
    source_contract::edit_settings(&mut project(), Path::new(ROOT));
}

#[test]
fn ignores() {
    source_contract::ignores(&project(), Path::new(ROOT));
}

#[test]
fn repositories() {
    let mut tree = project();
    for repo in source_contract::REPOS {
        let path = Path::new(ROOT).join(repo);
        tree.insert(path.join(".git/HEAD"), b"ref: refs/heads/main", 123);
        tree.insert(path.join("a.rs"), b"", 123);
    }
    source_contract::repositories(&tree, Path::new(ROOT));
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
    source_contract::suggestion_limit(&tree, root);
}
