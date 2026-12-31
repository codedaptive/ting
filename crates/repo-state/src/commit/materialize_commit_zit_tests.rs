// codechi:test zit
use std::path::Path;

use super::materialize_commit::materialize_commit;
use super::revision_vcs::RevisionVcs;
use crate::{Revision, RevisionEntry, RevisionEntryKind};

mod integration {
    use super::*;
    use crate::git::temp_dir;

    #[test]
    fn materialize_commit_writes_a_scope_file_over_the_size_limit_whole() {
        use RevisionEntryKind::{File, Link};
        let vcs = RevisionVcs {
            files_at_revision: Box::new(|_: &Revision| {
                let entry = |kind, path: &str, size| RevisionEntry::new(kind, path, path).with_size(Some(size));
                Ok(vec![
                    entry(File, ".gitignore", 12),
                    entry(File, "big.rs", 12),
                    entry(File, "ccting.json", 14),
                    entry(File, "rules.txt", 11),
                    entry(Link, "sub/.gitignore", 12),
                ])
            }),
            stored_contents_up_to: Box::new(|ids: &[String], max_bytes: u64| {
                let stored = |id: &String| match id.as_str() {
                    ".gitignore" => "gen/\nout.rs\n",
                    "big.rs" => "fn main() {}",
                    "ccting.json" => r#"{"exclude":[]}"#,
                    "rules.txt" => "deep/\n*.rs\n",
                    "sub/.gitignore" => "../rules.txt",
                    other => panic!("{other} is not in the commit"),
                };
                Ok(ids.iter().map(|id| stored(id).bytes().take(max_bytes as usize).collect()).collect())
            }),
            ..RevisionVcs::default()
        };
        let dir = temp_dir("materialize-scope-files");
        materialize_commit(&vcs, Path::new("/repo"), &Revision("c1".into()), &dir, 8).unwrap();
        #[rustfmt::skip]
        let rows: [(&str, &str, &[u8]); 4] = [
            ("a .gitignore over the limit", ".gitignore", b"gen/\nout.rs\n"),
            ("a ccting.json over the limit", "ccting.json", br#"{"exclude":[]}"#),
            ("a .gitignore that links to a file over the limit", "sub/.gitignore", b"deep/\n*.rs\n"),
            ("a source file over the limit keeps only its size", "big.rs", &[0; 12]),
        ];
        for (row, path, expected) in rows {
            assert_eq!(std::fs::read(dir.join(path)).unwrap(), expected, "{row}");
        }
    }
}
