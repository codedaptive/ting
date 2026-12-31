// codechi:test rit
use std::path::Path;

use super::{scope_digest, try_scope_digest};
use crate::commit::RevisionVcs;
use crate::git::temp_dir;

const CONFIG: &str = ::source_files::PROJECT_CONFIG_FILENAME;
const IGNORE: &str = ".gitignore";

fn lay(root: &Path, files: &[(&str, &[u8])]) {
    std::fs::create_dir_all(root).unwrap();
    for name in [CONFIG, IGNORE] {
        let _ = std::fs::remove_file(root.join(name));
    }
    for (name, body) in files {
        std::fs::write(root.join(name), body).unwrap();
    }
}

mod integration {
    use super::*;

    fn vcs_without_rules() -> RevisionVcs {
        RevisionVcs {
            ignore_rule_files: Box::new(|_| Ok(Vec::new())),
            ..RevisionVcs::default()
        }
    }

    #[test]
    fn try_scope_digest_distinguishes_missing_files_from_disk_errors() {
        let vcs = vcs_without_rules();
        for name in [CONFIG, IGNORE] {
            let dir = temp_dir(&format!("scope-digest-unread-{name}"));
            assert!(!try_scope_digest(&vcs, &dir).unwrap().is_empty(), "{name}");
            std::fs::create_dir(dir.join(name)).unwrap();
            assert!(try_scope_digest(&vcs, &dir).is_err(), "{name}");
            assert_eq!(scope_digest(&vcs, &dir), "", "{name}");
        }
    }

    #[test]
    fn scope_digest_changes_exactly_when_a_scope_file_content_changes() {
        let vcs = vcs_without_rules();
        let base: &[(&str, &[u8])] = &[(CONFIG, b"{}"), (IGNORE, b"gen.rs\n")];
        #[rustfmt::skip]
        let rows: [(&str, &[(&str, &[u8])], &[(&str, &[u8])], bool, bool); 7] = [
            ("the same contents", base, base, false, true),
            ("the same contents under another root: paths are not hashed", base, base, true, true),
            ("the project config file edited", base, &[(CONFIG, br#"{"exclude":["gen.rs"]}"#), (IGNORE, b"gen.rs\n")], false, false),
            (".gitignore edited", base, &[(CONFIG, b"{}"), (IGNORE, b"other.rs\n")], false, false),
            ("an empty .gitignore appears where none was", &[(CONFIG, b"{}")], &[(CONFIG, b"{}"), (IGNORE, b"")], false, false),
            ("the same text moved from the project config file to .gitignore", &[(CONFIG, b"x")], &[(IGNORE, b"x")], false, false),
            ("non-UTF-8 bytes that decode lossily to the same text: raw bytes are hashed", &[(IGNORE, b"\xff")], &[(IGNORE, b"\xfe")], false, false),
        ];
        for (i, (row, before, after, elsewhere, equal)) in rows.into_iter().enumerate() {
            let dir = temp_dir(&format!("scope-digest-{i}"));
            let first = dir.join("a");
            lay(&first, before);
            let digest_before = scope_digest(&vcs, &first);
            let second = if elsewhere { dir.join("b") } else { first };
            lay(&second, after);
            assert_eq!(scope_digest(&vcs, &second) == digest_before, equal, "{row}");
        }
    }
}
