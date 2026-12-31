// codechi:test zut
use std::path::{Path, PathBuf};

use super::unnamed_twin::unnamed_twin;
use ::shared::EntryKind::{Directory, File, Other, Symlink};
use ::shared::LinkTarget::{Broken, CannotFollow, Followed};
use ::shared::UnnamedEntry;

#[test]
fn zut_unnamed_twin_uses_walk_kind_and_valid_extension() {
    for (kind, target, extension, expected) in [
        (File, None, Some(b"rs".to_vec()), Some((Some("gen/\u{FFFD}7.rs"), File))),
        (File, None, Some(vec![0xff]), Some((None, File))),
        (Directory, None, None, Some((Some("gen/\u{FFFD}7"), Directory))),
        (Symlink, None, None, Some((Some("gen/\u{FFFD}7"), File))),
        (Symlink, Some(Followed(File)), Some(b"js".to_vec()), Some((Some("gen/\u{FFFD}7.js"), File))),
        (Symlink, Some(Followed(Directory)), None, Some((Some("gen/\u{FFFD}7"), Directory))),
        (Symlink, Some(Broken), None, None),
        (Symlink, Some(CannotFollow), None, None),
        (Symlink, Some(Followed(Other)), None, None),
        (Other, None, None, None),
    ] {
        let entry = UnnamedEntry { kind, target, extension, lossy_name: "\u{FFFD}example.bin".into() };
        assert_eq!(
            unnamed_twin(Path::new("gen"), 7, &entry),
            expected.map(|(path, kind)| (path.map(PathBuf::from), kind)),
            "{entry:?}"
        );
    }
}
