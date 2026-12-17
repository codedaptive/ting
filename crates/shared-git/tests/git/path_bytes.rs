use std::fs;

use shared::{test_repo::{git, init_repo}, test_support::TempDir};
use ccvcslib::{GitVcs, PathContent, UncommittedPath, Vcs, VcsError};

#[cfg(unix)]
use shared::test_repo::git_out;

#[cfg(unix)]
fn entry(path: &str, content: PathContent) -> UncommittedPath {
    UncommittedPath { path: path.as_bytes().to_vec(), content }
}

/// `git <args>` in `cwd` with `input` on stdin, its stdout trimmed; args are OS strings so a name may be any bytes.
#[cfg(unix)]
fn git_os(cwd: &std::path::Path, args: &[&std::ffi::OsStr], input: &[u8]) -> String {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("git runs");
    child.stdin.take().expect("stdin piped").write_all(input).expect("stdin written");
    let out = child.wait_with_output().expect("git ends");
    assert!(out.status.success(), "git {args:?} failed in {}", cwd.display());
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[cfg(unix)]
#[test]
fn uncommitted_paths_preserve_quoted_names_and_ids() {
    use std::ffi::OsStr;
    let tmp = TempDir::new("vcs-uncommitted-quoted");
    let repo = init_repo(&tmp.join("repo"));
    let cases = [
        ("\"quoted", b"quoted\n".as_slice()),
        ("back\\slash", b"backslash\n".as_slice()),
        ("carriage\rreturn", b"carriage\n".as_slice()),
        ("line\nfeed", b"linefeed\n".as_slice()),
        ("trailing\r", b"trailing\n".as_slice()),
    ];
    let mut expected = Vec::new();
    for (name, content) in cases {
        fs::write(repo.join(name), content).unwrap();
        let id = git_os(&tmp.path, &[OsStr::new("hash-object"), OsStr::new("--stdin")], content);
        expected.push(entry(name, PathContent::Id(id)));
    }
    assert_eq!(GitVcs::default().uncommitted_paths(&repo), Ok(expected));
}

#[cfg(unix)]
#[test]
fn uncommitted_paths_preserve_unreadable_file_failure() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = TempDir::new("vcs-uncommitted-unreadable");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("README.md"), "# changed\n").unwrap();
    let file = repo.join("secret.txt");
    fs::write(&file, "secret\n").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&file).is_ok() {
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
        return;
    }
    let found = GitVcs::default().uncommitted_paths(&repo);
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(matches!(found, Err(VcsError::Failed(_))), "{found:?}");
}

#[test]
fn uncommitted_paths_preserve_not_a_working_copy_error() {
    let tmp = TempDir::new("vcs-uncommitted-outside");
    let outside = tmp.join("plain");
    fs::create_dir(&outside).unwrap();
    assert_eq!(GitVcs::default().uncommitted_paths(&outside), Err(VcsError::NotAWorkingCopy));
}

#[cfg(unix)]
#[test]
fn uncommitted_paths_keep_the_bytes_of_a_non_utf8_name_only_in_the_index() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let tmp = TempDir::new("vcs-uncommitted-non-utf8-index");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("b.ts"), "export const b = 1;\n").unwrap();
    // The name goes into the index alone, never onto disk, so no file system has to hold it.
    let blob = git_os(&repo, &[OsStr::new("hash-object"), OsStr::new("-w"), OsStr::new("--stdin")], b"x\n");
    let mut cacheinfo = format!("100644,{blob},").into_bytes();
    cacheinfo.extend_from_slice(b"caf\xe9.ts");
    let update = [OsStr::new("update-index"), OsStr::new("--add"), OsStr::new("--cacheinfo")];
    git_os(&repo, &[&update[..], &[OsStr::from_bytes(&cacheinfo)]].concat(), b"");
    git(&repo, &["add", "b.ts"]);
    git(&repo, &["commit", "-q", "-m", "a name that is not UTF-8"]);
    fs::write(repo.join("b.ts"), "export const b = 2;\n").unwrap();
    let b = PathContent::Id(git_out(&repo, &["hash-object", "b.ts"]));
    // git status lists the name as deleted, its file never having been on disk; node orders the decodes
    // "b.ts" < "caf\u{FFFD}.ts". Guards the status read: decoding git's status output lossily would give the
    // bytes "caf\xef\xbf\xbd.ts". The file is Missing either way, so `path_of_bytes` is pinned by its own tests.
    assert_eq!(
        GitVcs::default().uncommitted_paths(&repo),
        Ok(vec![
            entry("b.ts", b),
            UncommittedPath { path: b"caf\xe9.ts".to_vec(), content: PathContent::Missing },
        ])
    );
}

#[cfg(unix)]
#[test]
fn uncommitted_paths_hash_an_untracked_file_whose_name_is_not_utf8() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    // EILSEQ, "Illegal byte sequence": macOS 92, Linux 84.
    const EILSEQ: i32 = if cfg!(target_os = "macos") { 92 } else { 84 };
    let tmp = TempDir::new("vcs-uncommitted-non-utf8-file");
    let repo = init_repo(&tmp.join("repo"));
    let name = OsStr::from_bytes(b"caf\xe9.ts");
    match fs::write(repo.join(name), "x\n") {
        // This file system cannot hold the name (APFS refuses it); the index-only test above and
        // path_of_bytes_tests carry the proof here.
        Err(error) if error.raw_os_error() == Some(EILSEQ) => return,
        written => written.unwrap(),
    }
    let id = PathContent::Id(git_os(&repo, &[OsStr::new("hash-object"), name], b""));
    assert_eq!(
        GitVcs::default().uncommitted_paths(&repo),
        Ok(vec![UncommittedPath { path: b"caf\xe9.ts".to_vec(), content: id }])
    );
}
