// codechi:test zut
use std::cell::Cell;
use std::path::Path;
use super::layer_reader::LayerReader;
use super::layer_reader_tests::memory;
use super::{HeldVerdict, SparseNotRead};
use ::shared::FileSourceError::{Io, NotADirectory, NotFound};

#[test]
fn read_layers_obeys_folder_and_error_precedence() {
    let root = ::shared::git::canonical_path(Path::new("/read-layers/top"));
    let source = memory(&root, &[]);
    let reader = LayerReader { disk: &source, commit: &source, root: &root,
        held: &|p| if p.starts_with("out") { HeldVerdict::NotHeld } else { HeldVerdict::Held },
        held_prefixes: &|_| None };
    for (rel, commit, disk, held, expected, disk_called) in [
        ("out", Err(Io("commit".into())), Ok(7), false, Err(Io("commit".into())), false),
        ("out", Err(NotFound), Ok(7), true, Ok((0, 7)), true),
        ("out", Err(NotFound), Ok(7), false, Err(NotFound), true),
        ("out", Err(NotADirectory), Ok(7), true, Ok((0, 7)), true),
        ("out", Err(NotADirectory), Ok(7), false, Err(NotADirectory), true),
        ("out", Ok(3), Err(Io("disk".into())), false, Err(Io("disk".into())), true),
        ("in", Err(NotFound), Ok(7), false, Ok((0, 7)), true),
        ("in", Ok(3), Err(NotFound), false, Err(NotFound), true),
    ] {
        let called = Cell::new(false);
        let result = reader.read_layers(&root.join(rel), rel, commit, || { called.set(true); disk }, |_| Ok(held));
        assert_eq!(result, expected, "{rel}");
        assert_eq!(called.get(), disk_called, "{rel}");
    }
}

#[test]
fn read_layers_unknown_disk_returns_not_read_without_calling_disk() {
    let root = ::shared::git::canonical_path(Path::new("/read-layers-unknown/top"));
    let source = memory(&root, &[]);
    let reader = LayerReader { disk: &source, commit: &source, root: &root,
        held: &|_| HeldVerdict::Unknown, held_prefixes: &|_| None };
    let called = Cell::new(false);
    let result = reader.read_layers(&root.join("unknown"), "unknown", Ok(3), || {
        called.set(true);
        Ok(7)
    }, |_| Ok(false));
    assert!(!called.get());
    assert_eq!(result, Err(SparseNotRead.into()));
}
