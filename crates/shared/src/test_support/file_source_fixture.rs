use std::ffi::OsString;

use crate::EntryKind;

pub struct FileSourceFixture {
    pub files: Vec<(String, Vec<u8>)>,
    pub links: Vec<(String, String)>,
    pub dirs: Vec<String>,
    pub others: Vec<String>,
    pub unnamed: Vec<(OsString, EntryKind)>,
    pub unnamed_links: Vec<(OsString, String)>,
}

#[cfg(unix)]
fn os_name(prefix: &str, invalid: usize, suffix: &str) -> OsString {
    use std::os::unix::ffi::OsStringExt;
    OsString::from_vec([prefix.as_bytes(), &[0xff, 0xfe][..invalid], suffix.as_bytes()].concat())
}

#[cfg(windows)]
fn os_name(prefix: &str, invalid: usize, suffix: &str) -> OsString {
    use std::os::windows::ffi::OsStringExt;
    OsString::from_wide(
        &prefix.encode_utf16().chain(std::iter::repeat_n(0xd800, invalid)).chain(suffix.encode_utf16()).collect::<Vec<_>>(),
    )
}

impl FileSourceFixture {
    pub fn contract() -> FileSourceFixture {
        FileSourceFixture {
            files: vec![
                ("ten.txt".into(), b"0123456789".to_vec()),
                ("big.txt".into(), b"01234567890123456789".to_vec()),
                ("bad.txt".into(), vec![0xff, 0xfe, 0xfd]),
                ("dir/b.rs".into(), b"fn b() {}".to_vec()),
                ("dir/sub/c.rs".into(), b"c".to_vec()),
            ],
            links: vec![
                ("link.txt".into(), "ten.txt".into()),
                ("dirlink".into(), "dir".into()),
                ("dir/sub/clink".into(), "c.rs".into()),
                ("broken".into(), "nowhere".into()),
                ("biglink".into(), "big.txt".into()),
                ("loop".into(), "loop".into()),
            ],
            dirs: vec!["empty".into()],
            others: vec!["fifo".into()],
            unnamed: vec![],
            unnamed_links: vec![],
        }
    }

    pub fn unnamed_contract() -> FileSourceFixture {
        FileSourceFixture {
            files: vec![
                ("target.txt".into(), b"t".to_vec()),
                ("main.rs".into(), b"fn main() {}".to_vec()),
                ("script".into(), b"#!/usr/bin/env python3\nprint('hi')\n".to_vec()),
                ("notes".into(), b"plain words\n".to_vec()),
            ],
            links: vec![("cycle".into(), "cycle".into())],
            dirs: vec![],
            others: vec![],
            unnamed: vec![
                (os_name("", 1, "source.rs"), EntryKind::File),
                (os_name("", 2, "pair.rs"), EntryKind::File),
                (os_name("", 1, "data.bin"), EntryKind::File),
                (os_name("", 1, "dir"), EntryKind::Directory),
                (os_name("dir/", 1, "nested.rs"), EntryKind::File),
                (os_name("dir/", 1, "alpha.rs"), EntryKind::File),
            ],
            unnamed_links: vec![
                (os_name("", 1, "filelink"), "target.txt".into()),
                (os_name("", 1, "srclink"), "main.rs".into()),
                (os_name("", 1, "datalink.bin"), "main.rs".into()),
                (os_name("", 1, "dirlink.d"), "dir".into()),
                (os_name("", 1, "broken.rs"), "nowhere".into()),
                (os_name("", 1, "loop.rs"), "cycle".into()),
                (os_name("", 1, "run"), "script".into()),
                (os_name("", 1, "readme"), "notes".into()),
            ],
        }
    }
}
