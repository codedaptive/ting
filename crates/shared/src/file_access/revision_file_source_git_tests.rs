// codechi:test zit
#[cfg(unix)]
mod integration {
    use std::fs;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{symlink, PermissionsExt};
    use std::path::PathBuf;

    use ccvcslib::{GitVcs, Revision, Vcs};
    use crate::test_repo::{git, git_stdin, init_repo, TempDir};
    use crate::test_support::{FileSourceFixture, MemoryFileSource};
    use crate::{EntryKind, FileRead, FileRequest, FileSource, FileSourceError, HeldPaths, RevisionFileSource};

    struct Fixture {
        temp: TempDir,
        root: PathBuf,
        vcs: GitVcs,
        revision: Revision,
        mixed: MemoryFileSource,
    }

    fn fixture() -> Fixture {
        let temp = TempDir::new("revision-file-source-git");
        let root = init_repo(&temp.join("repo"));
        git(&root, &["rm", "-rq", "README.md", "src"]);
        fs::create_dir_all(root.join("dir/sub")).unwrap();
        for (path, bytes) in [
            ("ten.txt", &b"0123456789"[..]),
            ("big.txt", &b"01234567890123456789"[..]),
            ("dir/b.rs", &b"fn b() {}"[..]),
            ("dir/sub/c.rs", &b"c"[..]),
            ("run.sh", &b"#!/bin/sh\n"[..]),
        ] {
            fs::write(root.join(path), bytes).unwrap();
        }
        fs::set_permissions(root.join("run.sh"), fs::Permissions::from_mode(0o755)).unwrap();
        symlink("ten.txt", root.join("link.txt")).unwrap();
        for (path, target) in [("dirlink", "dir"), ("broken", "nowhere"), ("biglink", "big.txt"), ("loop", "loop")] {
            symlink(target, root.join(path)).unwrap();
        }
        git(&root, &["add", "-A"]);
        let object = git_stdin(&root, &["hash-object", "-w", "--stdin"], b"invalid name");
        let mut index_line = b"100644 ".to_vec();
        index_line.extend_from_slice(object.strip_suffix(b"\n").unwrap());
        index_line.extend_from_slice(b"\tdir/bad\xff.rs\n100644 ");
        index_line.extend_from_slice(object.strip_suffix(b"\n").unwrap());
        index_line.extend_from_slice(b"\t\xffdir/file\n");
        git_stdin(&root, &["update-index", "--index-info"], &index_line);
        let object = git_stdin(&root, &["hash-object", "-w", "--stdin"], b"ten.txt");
        let mut index_line = b"120000 ".to_vec();
        index_line.extend_from_slice(object.strip_suffix(b"\n").unwrap());
        index_line.extend_from_slice(b"\t\xfflink.rs\n");
        git_stdin(&root, &["update-index", "--index-info"], &index_line);
        let object = git_stdin(&root, &["hash-object", "-w", "--stdin"], b"newline content");
        let mut index_line = b"100644 ".to_vec();
        index_line.extend_from_slice(object.strip_suffix(b"\n").unwrap());
        index_line.extend_from_slice(b"\tdir/run\npiece\0");
        index_line.extend_from_slice(b"160000 1111111111111111111111111111111111111111\tsub\0");
        git_stdin(&root, &["update-index", "-z", "--index-info"], &index_line);
        git(&root, &["commit", "-q", "--amend", "-m", "fixture"]);
        let vcs = GitVcs::default();
        let revision = vcs.revision(&root).unwrap();
        let mut held_fixture = FileSourceFixture {
            files: vec![], links: vec![], dirs: vec![], others: vec![], unnamed: vec![], unnamed_links: vec![],
        };
        held_fixture.files.push(("ten.txt".into(), b"edited!".to_vec()));
        let mixed = MemoryFileSource::from_fixture(&root, &held_fixture, None, false);
        Fixture { temp, root, vcs, revision, mixed }
    }

    impl Fixture {
        fn source(&self, mixed: bool) -> RevisionFileSource<'_, GitVcs> {
            RevisionFileSource::new(&self.vcs, &self.root, Some(&self.revision), mixed.then_some(HeldPaths {
                source: &self.mixed,
                is_held: &|p| matches!(p, "" | "ten.txt" | "big.txt"),
            }))
        }
    }

    #[test]
    fn zit_read_files() {
        let f = fixture();
        let source = f.source(false);
        let file = |path: &str, size, bytes: Option<&[u8]>| Ok(FileRead {
            path: f.root.join(path), size, modified_at: None, bytes: bytes.map(<[u8]>::to_vec),
        });
        let rows = [
            ("exact limit", "ten.txt", None, file("ten.txt", 10, Some(b"0123456789"))),
            ("actual over limit", "big.txt", None, file("big.txt", 20, None)),
            ("known exact size", "dir/b.rs", Some(9), file("dir/b.rs", 9, Some(b"fn b() {}"))),
            ("source-given oversize", "big.txt", Some(20), file("big.txt", 20, None)),
            ("missing", "missing.txt", None, Err(FileSourceError::NotFound)),
            ("directory", "dir", None, Err(FileSourceError::NotAFile)),
            ("wrong small size", "ten.txt", Some(1), file("ten.txt", 10, Some(b"0123456789"))),
            ("wrong small size for big file", "big.txt", Some(1), file("big.txt", 20, None)),
            ("link", "link.txt", None, Err(FileSourceError::NotAFile)),
            ("directory link", "dirlink", None, Err(FileSourceError::NotAFile)),
            ("broken link", "broken", None, Err(FileSourceError::NotAFile)),
            ("large file link", "biglink", None, Err(FileSourceError::NotAFile)),
            ("loop link", "loop", None, Err(FileSourceError::NotAFile)),
            ("executable", "run.sh", None, file("run.sh", 10, Some(b"#!/bin/sh\n"))),
            ("nested repository", "sub", None, Err(FileSourceError::NotAFile)),
        ];
        let requests: Vec<_> = rows.iter().map(|(_, path, size, _)| FileRequest { path: f.root.join(path), size: *size }).collect();
        let results = source.read_files(&requests, 10);
        assert_eq!(results.len(), rows.len(), "batch result count");
        for ((name, _, _, expected), actual) in rows.into_iter().zip(results) {
            assert_eq!(actual, expected, "{name}");
        }
        assert_eq!(source.read_files(&[], 10), vec![], "empty batch");
        let request = FileRequest { path: f.root.join("big.txt"), size: None };
        assert_eq!(source.read_files(&[request], u64::MAX), vec![file("big.txt", 20, Some(b"01234567890123456789"))], "unlimited");
        let mixed = f.source(true);
        let rows = [
            ("held edited", "ten.txt", file("ten.txt", 7, Some(b"edited!"))),
            ("held deleted", "big.txt", Err(FileSourceError::NotFound)),
            ("left out", "dir/b.rs", file("dir/b.rs", 9, Some(b"fn b() {}"))),
        ];
        for (name, path, expected) in rows {
            assert_eq!(mixed.read_files(&[FileRequest { path: f.root.join(path), size: None }], 10), vec![expected], "{name}");
        }
    }

    #[test]
    fn zit_read_file() {
        let f = fixture();
        for (mixed, name, path, expected) in [
            (false, "unlimited", "big.txt", Ok((20, Some(&b"01234567890123456789"[..])))),
            (false, "newline", "dir/run\npiece", Ok((15, Some(&b"newline content"[..])))),
            (true, "held edited", "ten.txt", Ok((7, Some(&b"edited!"[..])))),
            (true, "held deleted", "big.txt", Err(FileSourceError::NotFound)),
            (true, "left out", "dir/b.rs", Ok((9, Some(&b"fn b() {}"[..])))),
        ] {
            let expected = expected.map(|(size, bytes)| FileRead { path: f.root.join(path), size, modified_at: None, bytes: bytes.map(<[u8]>::to_vec) });
            assert_eq!(f.source(mixed).read_file(&f.root.join(path), u64::MAX), expected, "{name}");
        }
        let source = f.source(false);
        let bad = f.root.join("dir").join(std::ffi::OsStr::from_bytes(b"bad\xff.rs"));
        assert_eq!(source.read_file(&bad, u64::MAX), Ok(FileRead { path: bad, size: 12, modified_at: None, bytes: Some(b"invalid name".to_vec()) }), "raw path");
        let source = RevisionFileSource::new(&f.vcs, &f.root, None, None);
        assert_eq!(source.read_file(&f.root.join("ten.txt"), 10), Err(FileSourceError::NotFound), "no revision");
        let request = FileRequest { path: f.root.join("big.txt"), size: Some(20) };
        assert_eq!(source.read_files(&[request], 10), vec![Err(FileSourceError::NotFound)], "oversize without revision");
    }

    #[test]
    fn zit_list_directory() {
        use EntryKind::{Directory, File, Other, Symlink};
        let f = fixture();
        for (mixed, name, path, expected) in [
            (false, "root", "", Ok(vec![("big.txt", File), ("biglink", Symlink), ("broken", Symlink), ("dir", Directory), ("dirlink", Symlink), ("link.txt", Symlink), ("loop", Symlink), ("run.sh", File), ("sub", Other), ("ten.txt", File)])),
            (false, "dir and non-UTF-8 name", "dir", Ok(vec![("b.rs", File), ("run\npiece", File), ("sub", Directory)])),
            (false, "missing", "missing.txt", Err(FileSourceError::NotFound)),
            (false, "file", "ten.txt", Err(FileSourceError::NotADirectory)),
            (false, "directory link", "dirlink", Err(FileSourceError::NotADirectory)),
            (true, "mixed root", "", Ok(vec![("biglink", Symlink), ("broken", Symlink), ("dir", Directory), ("dirlink", Symlink), ("link.txt", Symlink), ("loop", Symlink), ("run.sh", File), ("sub", Other), ("ten.txt", File)])),
        ] {
            let actual = f.source(mixed).list_directory(&f.root.join(path)).map(|listing| {
                if path == "dir" {
                    assert_eq!(listing.unnamed.len(), 1, "{name}");
                    assert_eq!((listing.unnamed[0].kind, listing.unnamed[0].extension.as_deref(), &listing.unnamed[0].target), (File, Some(&b"rs"[..]), &None), "{name}");
                } else if path.is_empty() {
                    let mut unnamed: Vec<_> = listing.unnamed.iter().map(|entry| {
                        (entry.lossy_name.as_str(), entry.kind, entry.extension.as_deref(), &entry.target)
                    }).collect();
                    unnamed.sort_by_key(|entry| entry.0);
                    assert_eq!(unnamed, vec![
                        ("\u{FFFD}dir", Directory, None, &None),
                        ("\u{FFFD}link.rs", Symlink, Some(&b"rs"[..]), &None),
                    ], "{name}: unnamed entries");
                } else {
                    assert!(listing.unnamed.is_empty(), "{name}: unnamed entries");
                }
                let mut entries: Vec<_> = listing.entries.into_iter().map(|entry| (entry.name, entry.kind)).collect();
                entries.sort_by(|a, b| a.0.cmp(&b.0));
                entries
            });
            let expected = expected.map(|entries| entries.into_iter().map(|(n, kind)| (n.to_string(), kind)).collect());
            assert_eq!(actual, expected, "{name}");
        }
    }

    #[test]
    fn zit_unnamed_paths() {
        let f = fixture();
        let dir = f.root.join("dir");
        let entries = f.source(false).unnamed_paths(&dir).unwrap();
        assert_eq!(entries.len(), 1, "invalid name");
        assert_eq!((entries[0].0.kind, entries[0].0.extension.as_deref(), &entries[0].0.target), (EntryKind::File, Some(&b"rs"[..]), &None));
        assert_eq!(entries[0].1.parent(), Some(dir.as_path()));
        assert_eq!(entries[0].1.file_name().unwrap().as_bytes(), b"bad\xff.rs");
        let mut entries = f.source(false).unnamed_paths(&f.root).unwrap();
        entries.sort_by(|a, b| a.1.cmp(&b.1));
        assert_eq!(entries.len(), 2, "root invalid names");
        for ((entry, path), (raw, kind, extension, lossy)) in entries.iter().zip([
            (&b"\xffdir"[..], EntryKind::Directory, None, "\u{FFFD}dir"),
            (&b"\xfflink.rs"[..], EntryKind::Symlink, Some(&b"rs"[..]), "\u{FFFD}link.rs"),
        ]) {
            assert_eq!((entry.kind, entry.extension.as_deref(), &entry.target, entry.lossy_name.as_str()), (kind, extension, &None, lossy));
            assert_eq!(path.parent(), Some(f.root.as_path()));
            assert_eq!(path.file_name().unwrap().as_bytes(), raw);
        }
    }

    #[test]
    fn zit_is_dir() {
        let f = fixture();
        let source = f.source(false);
        for (path, expected) in [("", true), ("dir", true), ("dir/sub", true), ("ten.txt", false), ("missing.txt", false), ("link.txt", false), ("dirlink", false), ("broken", false), ("biglink", false), ("loop", false)] {
            assert_eq!(source.is_dir(&f.root.join(path)), expected, "{path:?}");
        }
    }

    #[test]
    fn zit_canonicalize() {
        let f = fixture();
        let alias = f.temp.join("alias");
        symlink(&f.root, &alias).unwrap();
        let held_fixture = FileSourceFixture {
            files: vec![], links: vec![("alias".into(), "repo".into())], dirs: vec!["repo".into()],
            others: vec![], unnamed: vec![], unnamed_links: vec![],
        };
        let held = MemoryFileSource::from_fixture(&f.temp.path, &held_fixture, None, false);
        let source = RevisionFileSource::new(&f.vcs, &alias, Some(&f.revision), Some(HeldPaths {
            source: &held, is_held: &|_| false,
        }));
        assert_eq!(source.canonicalize(&alias.join("dir/b.rs")), Ok(f.root.join("dir/b.rs")));
        let source = f.source(false);
        for (path, expected) in [("ten.txt", Ok(f.root.join("ten.txt"))), ("dir/b.rs", Ok(f.root.join("dir/b.rs"))), ("missing.txt", Err(FileSourceError::NotFound))] {
            assert_eq!(source.canonicalize(&f.root.join(path)), expected, "{path}");
        }
        for path in ["link.txt", "link.txt/x", "dirlink", "dirlink/b.rs", "broken", "biglink", "loop"] {
            assert!(matches!(source.canonicalize(&f.root.join(path)), Err(FileSourceError::Io(_))), "{path}");
        }
    }

    #[test]
    fn zit_metadata() {
        let f = fixture();
        for (mixed, path, expected) in [
            (false, "ten.txt", Ok((EntryKind::File, 10))),
            (false, "big.txt", Ok((EntryKind::File, 20))),
            (false, "link.txt", Err(FileSourceError::NotAFile)),
            (false, "dirlink", Err(FileSourceError::NotAFile)),
            (false, "broken", Err(FileSourceError::NotAFile)),
            (false, "biglink", Err(FileSourceError::NotAFile)),
            (false, "loop", Err(FileSourceError::NotAFile)),
            (false, "sub", Err(FileSourceError::NotAFile)),
            (true, "big.txt", Err(FileSourceError::NotFound)),
        ] {
            let actual = f.source(mixed).metadata(&f.root.join(path)).map(|m| {
                assert_eq!(m.modified_at, None, "{path}: modified_at");
                assert_eq!(m.identity, None, "{path}: identity");
                (m.kind, m.size)
            });
            assert_eq!(actual, expected, "{path}");
        }
    }

    #[test]
    fn zit_symlink_metadata_and_read_link() {
        use EntryKind::{Directory, File, Symlink};
        use FileSourceError::{NotALink, NotFound};
        let f = fixture();
        let source = f.source(false);
        for (path, metadata, link) in [
            ("link.txt", Ok((Symlink, 7)), Ok(PathBuf::from("ten.txt"))),
            ("ten.txt", Ok((File, 10)), Err(NotALink)),
            ("run.sh", Ok((File, 10)), Err(NotALink)),
            ("dir", Ok((Directory, 0)), Err(NotALink)),
            ("missing.txt", Err(NotFound), Err(NotFound)),
        ] {
            let actual = source.symlink_metadata(&f.root.join(path)).map(|m| (m.kind, m.size));
            assert_eq!(actual, metadata, "symlink_metadata {path}");
            assert_eq!(source.read_link(&f.root.join(path)), link, "read_link {path}");
        }
    }

    #[test]
    fn zit_exists() {
        let f = fixture();
        let source = f.source(false);
        for (path, expected) in [("ten.txt", true), ("dir", true), ("link.txt", true), ("dirlink", true), ("broken", true), ("biglink", true), ("loop", true), ("missing.txt", false)] {
            assert_eq!(source.exists(&f.root.join(path)), expected, "{path}");
        }
    }
}
