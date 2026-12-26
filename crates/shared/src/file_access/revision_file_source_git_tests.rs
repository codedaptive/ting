// codechi:test zit
#[cfg(unix)]
mod integration {
    use std::fs;
    use std::io::Write;
    use std::os::unix::fs::{symlink, PermissionsExt};
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};

    use ccvcslib::{GitVcs, Revision, Vcs};
    use crate::test_repo::{git, init_repo, TempDir};
    use crate::test_support::{FileSourceFixture, MemoryFileSource};
    use crate::{EntryKind, FileRead, FileRequest, FileSource, FileSourceError, RevisionFileSource};

    struct Fixture {
        _temp: TempDir,
        root: PathBuf,
        vcs: GitVcs,
        revision: Revision,
        empty: MemoryFileSource,
        mixed: MemoryFileSource,
    }

    fn git_input(root: &Path, args: &[&str], input: &[u8]) -> Vec<u8> {
        let mut child = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(root)
            .env("GIT_CONFIG_GLOBAL", "/nonexistent/tessera-test-repo-gitconfig")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("XDG_CONFIG_HOME", "/nonexistent/tessera-test-repo-xdg")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GIT_COMMON_DIR")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn().unwrap();
        child.stdin.take().unwrap().write_all(input).unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "git {args:?}");
        output.stdout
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
        git(&root, &["add", "-A"]);
        let object = git_input(&root, &["hash-object", "-w", "--stdin"], b"invalid name");
        let mut index_line = b"100644 ".to_vec();
        index_line.extend_from_slice(object.strip_suffix(b"\n").unwrap());
        index_line.extend_from_slice(b"\tdir/bad\xff.rs\n");
        git_input(&root, &["update-index", "--index-info"], &index_line);
        git(&root, &["commit", "-q", "--amend", "-m", "fixture"]);
        let vcs = GitVcs::default();
        let revision = vcs.revision(&root).unwrap();
        let mut held_fixture = FileSourceFixture {
            files: vec![], links: vec![], dirs: vec![], others: vec![], unnamed: vec![], unnamed_links: vec![],
        };
        let empty = MemoryFileSource::from_fixture(&root, &held_fixture, None, false);
        held_fixture.files.push(("ten.txt".into(), b"edited!".to_vec()));
        let mixed = MemoryFileSource::from_fixture(&root, &held_fixture, None, false);
        Fixture { _temp: temp, root, vcs, revision, empty, mixed }
    }

    impl Fixture {
        fn source(&self, mixed: bool) -> RevisionFileSource<'_, GitVcs> {
            RevisionFileSource {
                vcs: &self.vcs,
                root: &self.root,
                revision: Some(&self.revision),
                held: if mixed { &self.mixed } else { &self.empty },
                is_held: if mixed { &|p| matches!(p, "" | "ten.txt" | "big.txt") } else { &|_| false },
            }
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
            ("executable", "run.sh", None, file("run.sh", 10, Some(b"#!/bin/sh\n"))),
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
            (true, "held edited", "ten.txt", Ok((7, Some(&b"edited!"[..])))),
            (true, "held deleted", "big.txt", Err(FileSourceError::NotFound)),
            (true, "left out", "dir/b.rs", Ok((9, Some(&b"fn b() {}"[..])))),
        ] {
            let expected = expected.map(|(size, bytes)| FileRead { path: f.root.join(path), size, modified_at: None, bytes: bytes.map(<[u8]>::to_vec) });
            assert_eq!(f.source(mixed).read_file(&f.root.join(path), u64::MAX), expected, "{name}");
        }
        let source = RevisionFileSource { revision: None, ..f.source(false) };
        assert_eq!(source.read_file(&f.root.join("ten.txt"), 10), Err(FileSourceError::NotFound), "no revision");
        let request = FileRequest { path: f.root.join("big.txt"), size: Some(20) };
        assert_eq!(source.read_files(&[request], 10), vec![Ok(FileRead { path: f.root.join("big.txt"), size: 20, modified_at: None, bytes: None })], "oversize without revision");
    }

    #[test]
    fn zit_list_directory() {
        use EntryKind::{Directory, File, Symlink};
        let f = fixture();
        for (mixed, name, path, expected) in [
            (false, "root", "", Ok(vec![("big.txt", File), ("dir", Directory), ("link.txt", Symlink), ("run.sh", File), ("ten.txt", File)])),
            (false, "dir and non-UTF-8 name", "dir", Ok(vec![("b.rs", File), ("sub", Directory)])),
            (false, "missing", "missing.txt", Err(FileSourceError::NotFound)),
            (false, "file", "ten.txt", Err(FileSourceError::NotADirectory)),
            (true, "mixed root", "", Ok(vec![("dir", Directory), ("link.txt", Symlink), ("run.sh", File), ("ten.txt", File)])),
        ] {
            let actual = f.source(mixed).list_directory(&f.root.join(path)).map(|listing| {
                assert!(listing.unnamed.is_empty(), "{name}: unnamed entries");
                let mut entries: Vec<_> = listing.entries.into_iter().map(|entry| (entry.name, entry.kind)).collect();
                entries.sort_by(|a, b| a.0.cmp(&b.0));
                entries
            });
            let expected = expected.map(|entries| entries.into_iter().map(|(n, kind)| (n.to_string(), kind)).collect());
            assert_eq!(actual, expected, "{name}");
        }
    }

    #[test]
    fn zit_is_dir() {
        let f = fixture();
        let source = f.source(false);
        for (path, expected) in [("", true), ("dir", true), ("dir/sub", true), ("ten.txt", false), ("missing.txt", false), ("link.txt", false)] {
            assert_eq!(source.is_dir(&f.root.join(path)), expected, "{path:?}");
        }
    }

    #[test]
    fn zit_canonicalize() {
        let f = fixture();
        let source = f.source(false);
        for (path, expected) in [("ten.txt", Ok(f.root.join("ten.txt"))), ("dir/b.rs", Ok(f.root.join("dir/b.rs"))), ("missing.txt", Err(FileSourceError::NotFound))] {
            assert_eq!(source.canonicalize(&f.root.join(path)), expected, "{path}");
        }
        for path in ["link.txt", "link.txt/x"] {
            assert!(matches!(source.canonicalize(&f.root.join(path)), Err(FileSourceError::Io(_))), "{path}");
        }
    }

    #[test]
    fn zit_metadata() {
        let f = fixture();
        for (mixed, path, expected) in [
            (false, "ten.txt", Ok((EntryKind::File, Some(10)))),
            (false, "big.txt", Ok((EntryKind::File, Some(20)))),
            (false, "dir", Ok((EntryKind::Directory, None))),
            (false, "missing.txt", Err(FileSourceError::NotFound)),
            (false, "link.txt", Err(FileSourceError::NotAFile)),
            (true, "big.txt", Err(FileSourceError::NotFound)),
        ] {
            let actual = f.source(mixed).metadata(&f.root.join(path)).map(|m| {
                assert_eq!(m.modified_at, None, "{path}: modified_at");
                assert_eq!(m.identity, None, "{path}: identity");
                (m.kind, m.size)
            });
            match expected {
                Ok((kind, size)) => {
                    let (actual_kind, actual_size) = actual.unwrap_or_else(|e| panic!("{path}: {e:?}"));
                    assert_eq!(actual_kind, kind, "{path}: kind");
                    if let Some(size) = size { assert_eq!(actual_size, size, "{path}: size"); }
                }
                Err(error) => assert_eq!(actual, Err(error), "{path}"),
            }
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
        for (path, expected) in [("ten.txt", true), ("dir", true), ("link.txt", true), ("missing.txt", false)] {
            assert_eq!(source.exists(&f.root.join(path)), expected, "{path}");
        }
    }
}
