// codechi:test zut
use std::path::{Path, PathBuf};

use super::outside_inputs_digest::outside_inputs_digest;
use super::revision_vcs::RevisionVcs;

mod integration {
    use super::*;
    use crate::git::temp_dir;

    fn rules(paths: Vec<PathBuf>) -> RevisionVcs {
        RevisionVcs { ignore_rule_files: Box::new(move |_: &Path| Ok(paths.clone())), ..RevisionVcs::default() }
    }

    #[test]
    fn outside_inputs_digest_moves_exactly_with_the_rule_files_outside_the_repository() {
        #[rustfmt::skip]
        let rows: [(&str, &[u8], &[u8], &[u8], &[u8], bool); 4] = [
            ("nothing changed", b"*.log\n", b"*.log\n", b"gen/\n", b"gen/\n", true),
            ("the excludes file outside the repository changed", b"*.log\n", b"*.tmp\n", b"gen/\n", b"gen/\n", false),
            ("the exclude file inside the repository changed: it is not an outside input", b"*.log\n", b"*.log\n", b"gen/\n", b"out/\n", true),
            ("the outside file's bytes changed at the same length", b"ab", b"ba", b"", b"", false),
        ];
        for (i, (row, outside_before, outside_after, inside_before, inside_after, equal)) in rows.into_iter().enumerate() {
            let dir = temp_dir(&format!("outside-inputs-{i}"));
            let repository = dir.join("repo.git");
            std::fs::create_dir_all(repository.join("info")).unwrap();
            let inside = repository.join("info").join("exclude");
            let outside = dir.join("excludes");
            let vcs = rules(vec![inside.clone(), outside.clone()]);
            std::fs::write(&outside, outside_before).unwrap();
            std::fs::write(&inside, inside_before).unwrap();
            let before = outside_inputs_digest(&vcs, &repository);
            std::fs::write(&outside, outside_after).unwrap();
            std::fs::write(&inside, inside_after).unwrap();
            assert_eq!(outside_inputs_digest(&vcs, &repository) == before, equal, "{row}");
        }
    }

    #[test]
    fn outside_inputs_digest_tells_an_absent_file_and_unreadable_rules_from_an_empty_file() {
        let dir = temp_dir("outside-inputs-absent");
        let repository = dir.join("repo.git");
        std::fs::create_dir_all(&repository).unwrap();
        let outside = dir.join("excludes");
        let vcs = rules(vec![outside.clone()]);
        let absent = outside_inputs_digest(&vcs, &repository);
        std::fs::write(&outside, b"").unwrap();
        let empty = outside_inputs_digest(&vcs, &repository);
        let unknown = outside_inputs_digest(&RevisionVcs::default(), &repository);
        assert_ne!(absent, empty);
        assert_ne!(unknown, empty);
        assert_ne!(unknown, absent);
    }
}
