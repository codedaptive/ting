// codechi:test zit
mod integration {
    use std::ffi::OsStr;
    use std::io::ErrorKind;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::FileTypeExt;

    use super::super::{make_fifo, TempDir};

    #[test]
    fn zit_make_fifo_makes_a_named_pipe_or_says_why_not() {
        let dir = TempDir::new("make-fifo-test");
        let pipe = dir.join("pipe");
        let nul = dir.path.join(OsStr::from_bytes(b"pi\0pe"));
        for (row, path, expected) in [
            ("new path", &pipe, None),
            ("same path again", &pipe, Some(ErrorKind::AlreadyExists)),
            ("NUL byte in path", &nul, Some(ErrorKind::InvalidInput)),
        ] {
            match (make_fifo(path), expected) {
                (Ok(()), None) => {
                    let file_type = std::fs::symlink_metadata(path).unwrap().file_type();
                    assert!(file_type.is_fifo(), "{row}");
                    assert!(!file_type.is_file(), "{row}");
                }
                (Err(error), Some(kind)) => assert_eq!(error.kind(), kind, "{row}"),
                (answer, _) => panic!("{row}: got {answer:?}, want {expected:?}"),
            }
        }
    }
}
