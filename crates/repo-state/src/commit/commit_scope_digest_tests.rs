// codechi:test zut
use std::path::Path;

use super::commit_scope_digest::commit_scope_digest;
use super::revision_vcs::RevisionVcs;
use crate::Revision;

const CONFIG: &str = ::source_files::PROJECT_CONFIG_FILENAME;
const IGNORE: &str = ".gitignore";

type Files = &'static [(&'static str, &'static [u8])];

fn commits(first: Files, second: Files) -> RevisionVcs {
    RevisionVcs {
        file_bytes_at_revision: Box::new(move |revision: &Revision, path: &str| {
            let files = if revision.0 == "c1" { first } else { second };
            Ok(files.iter().find(|(name, _)| *name == path).map(|(_, bytes)| bytes.to_vec()))
        }),
        ignore_rule_files: Box::new(|_| Ok(vec![])),
        ..RevisionVcs::default()
    }
}

#[test]
fn commit_scope_digest_changes_exactly_when_a_scope_file_at_the_commit_changes() {
    let base: Files = &[(CONFIG, b"{}"), (IGNORE, b"gen.rs\n")];
    #[rustfmt::skip]
    let rows: [(&str, Files, Files, &str, bool); 7] = [
        ("the same scope files at both commits", base, base, "/repo", true),
        ("the same scope files read through another folder: folders are not hashed", base, base, "/elsewhere", true),
        ("the project config file differs at the second commit", base, &[(CONFIG, br#"{"exclude":["gen.rs"]}"#), (IGNORE, b"gen.rs\n")], "/repo", false),
        (".gitignore differs at the second commit", base, &[(CONFIG, b"{}"), (IGNORE, b"other.rs\n")], "/repo", false),
        ("an empty .gitignore at the second commit where the first has none", &[(CONFIG, b"{}")], &[(CONFIG, b"{}"), (IGNORE, b"")], "/repo", false),
        ("the same text in the project config file at one and .gitignore at the other", &[(CONFIG, b"x")], &[(IGNORE, b"x")], "/repo", false),
        ("non-UTF-8 bytes that decode lossily to the same text: raw bytes are hashed", &[(IGNORE, b"\xff")], &[(IGNORE, b"\xfe")], "/repo", false),
    ];
    for (row, first, second, other_dir, equal) in rows {
        let vcs = commits(first, second);
        let before = commit_scope_digest(&vcs, Path::new("/repo"), &Revision("c1".into()));
        let after = commit_scope_digest(&vcs, Path::new(other_dir), &Revision("c2".into()));
        assert_eq!(before == after, equal, "{row}");
    }
}
