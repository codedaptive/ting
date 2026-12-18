// codechi:test zit
use super::canonical_path;
use crate::test_repo::TempDir;

#[cfg(unix)]
#[test]
fn an_existing_path_is_its_realpath() {
    let tmp = TempDir::new("canon-real");
    std::fs::create_dir(tmp.join("real")).unwrap();
    std::os::unix::fs::symlink(tmp.join("real"), tmp.join("link")).unwrap();
    assert_eq!(canonical_path(&tmp.join("link")), tmp.join("real"));
    assert_eq!(canonical_path(&tmp.join("real/../real")), tmp.join("real"));
}

#[cfg(windows)]
#[test]
fn an_existing_path_on_windows_is_its_plain_realpath() {
    let tmp = TempDir::new("canon-plain");
    let got = canonical_path(&tmp.path);
    let got = got.to_string_lossy();
    let verbatim = std::fs::canonicalize(&tmp.path).unwrap();
    let verbatim = verbatim.to_string_lossy();
    assert!(verbatim.starts_with(r"\\?\"), "{verbatim}");
    assert!(!got.starts_with(r"\\?\") && !got.starts_with(r"\\.\"), "{got}");
    assert_eq!(got, &verbatim[4..]);
    let b = got.as_bytes();
    assert!(b[0].is_ascii_alphabetic() && &b[1..3] == b":\\", "{got}");
}

#[test]
fn a_missing_path_is_the_normalised_absolute_path() {
    let tmp = TempDir::new("canon-missing");
    assert_eq!(canonical_path(&tmp.join("gone/./x/..")), tmp.join("gone"));
}

#[cfg(windows)]
#[test]
fn a_name_with_a_lone_surrogate_keeps_every_unit() {
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    let tmp = TempDir::new("canon-wide");
    let name = [vec![u16::from(b'a'), 0xD800], "b".encode_utf16().collect()].concat();
    // TempDir's path is the `\\?\` spelling on Windows, so this is the prefixed form.
    let dir = tmp.path.join(OsString::from_wide(&name));
    std::fs::create_dir(&dir).unwrap();
    let got = canonical_path(&dir);
    let last: Vec<u16> = got.file_name().unwrap().encode_wide().collect();
    assert_eq!(last, name);
}

mod integration {
    use super::{canonical_path, TempDir};

    #[cfg(unix)]
    #[test]
    fn zit_parent_after_a_symlink_is_the_targets_parent() {
        let tmp = TempDir::new("canon-link-parent");
        std::fs::create_dir_all(tmp.join("a/target")).unwrap();
        std::fs::create_dir(tmp.join("b")).unwrap();
        std::os::unix::fs::symlink(tmp.join("a/target"), tmp.join("b/link")).unwrap();
        assert_eq!(canonical_path(&tmp.join("b/link/..")), tmp.join("a"));
    }

    #[cfg(unix)]
    #[test]
    fn zit_a_missing_path_under_a_symlinked_parent_keeps_its_text_form() {
        let tmp = TempDir::new("canon-link-missing");
        std::fs::create_dir_all(tmp.join("a/target")).unwrap();
        std::fs::create_dir(tmp.join("b")).unwrap();
        std::os::unix::fs::symlink(tmp.join("a/target"), tmp.join("b/link")).unwrap();
        assert_eq!(
            canonical_path(&tmp.join("b/link/missing")),
            tmp.join("b/link/missing")
        );
    }

    #[cfg(windows)]
    #[test]
    fn zit_a_verbatim_input_returns_the_plain_path() {
        let tmp = TempDir::new("canon-verbatim");
        let plain = tmp.path.to_str().unwrap().strip_prefix(r"\\?\").unwrap();
        let verbatim = format!(r"\\?\{plain}");
        assert_eq!(canonical_path(verbatim.as_ref()), std::path::Path::new(plain));
    }
}
