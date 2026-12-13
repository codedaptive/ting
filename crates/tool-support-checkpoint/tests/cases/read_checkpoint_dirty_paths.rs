use super::*;

#[test]
fn dirty_hash_keeps_raw_paths_and_vcs_order() {
    for (entries, expected) in [
        (
            vec![
                UncommittedPath { path: b"c.rs".to_vec(), content: PathContent::Folder },
                UncommittedPath { path: b"b.rs".to_vec(), content: PathContent::Missing },
                UncommittedPath {
                    path: b"a.rs".to_vec(),
                    content: PathContent::Id("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()),
                },
            ],
            "301cde28b741a7c1f0ad638143f7e1c69ceb7974fab9a3fb2c39f747b1bcd53b",
        ),
        (
            vec![UncommittedPath {
                path: b"\xff.rs".to_vec(),
                content: PathContent::Id("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()),
            }],
            "7012faa7652be8c25c06da7dc3e243f8374d2c6a41167f9377529f02340ec5af",
        ),
        (
            vec![
                UncommittedPath {
                    path: "～".as_bytes().to_vec(),
                    content: PathContent::Id("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()),
                },
                UncommittedPath {
                    path: "😀".as_bytes().to_vec(),
                    content: PathContent::Id("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into()),
                },
            ],
            "bbf3594ab8c9fc02125590fef2da21cb6a2f3f4c81b738fedd3e119af36fc564",
        ),
    ] {
        let vcs = fake(Ok(Revision("head".into())), Ok(entries));
        let checkpoint = read_checkpoint(Path::new("/project"), &vcs, || Some(0));
        assert_eq!(checkpoint.dirty, Dirty::Hash(expected.into()));
    }
}
