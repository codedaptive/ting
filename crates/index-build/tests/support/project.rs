use shared::test_support::TempDir;
use store_handle::Store;
use index_types::IndexOptions;

/// Give each fixture the same pool size, independent of the host's available memory.
pub(super) fn options<'a>() -> IndexOptions<'a> {
    IndexOptions { resolve_workers: Some(2), ..IndexOptions::default() }
}

pub(super) fn write(root: &std::path::Path, rel: &str, body: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

/// A folder outside git (discovery walks it), with a Rust module root, two good modules and an undeclared file the
/// kernel defers and the walker recovers. The root declares only the valid modules, so `a`'s cross-file import is a real Rust binding.
pub(super) fn project(name: &str) -> (::shared::test_support::TempDir, Store) {
    let dir = TempDir::new(name);
    let root = dir.join("project");
    write(&root, "src/a.rs", "use crate::b::b;\npub fn a() { b(); }\n");
    write(&root, "src/lib.rs", "mod a;\nmod b;\n");
    write(&root, "src/b.rs", "pub fn b() {}\n");
    write(&root, "src/broken.rs", "fn broken( {\n");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    (dir.subdir("project"), store)
}
