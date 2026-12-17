// codechi:test rit
use std::path::Path;

use super::scope_digest::scope_digest;
use ::repo_state::git::fake_vcs::FakeVcs;
use ::repo_state::git::temp_dir;

const CONFIG: &str = ::source_files::PROJECT_CONFIG_FILENAME;
const IGNORE: &str = ".gitignore";

/// Removes both scope files from `root`, then writes `files` there.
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

    #[test]
    fn scope_digest_changes_exactly_when_a_scope_file_content_changes() {
        // FakeVcs::default() cannot name its rule files, so only the project config file and .gitignore vary here.
        let vcs = FakeVcs::default();
        let base: &[(&str, &[u8])] = &[(CONFIG, b"{}"), (IGNORE, b"gen.rs\n")];
        // (row, files before, files after, after under another root folder, digests equal)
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
