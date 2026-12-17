// codechi:test zit
//! Tests of `writer_pid_path_in`: a real temp root, since a named folder's path is of the canonical root.

use super::test_project::project;
use super::{writer_pid_path, writer_pid_path_in};

mod integration {
    use super::*;

    #[test]
    fn zit_writer_pid_path_in_is_the_named_folder_of_the_canonical_root_or_the_default() {
        let (tmp, root) = project("writer-path-in", "p");
        std::fs::create_dir(root.join("sub")).unwrap();
        let canonical = std::fs::canonicalize(&root).unwrap();
        let missing = tmp.join("missing");
        let rows = [
            ("named", root.clone(), Some("cg-alt"), "writer.pid", canonical.join("cg-alt/writer.pid")),
            ("named rebuild", root.clone(), Some("cg-alt"), "rebuild.pid", canonical.join("cg-alt/rebuild.pid")),
            ("other spelling", root.join("sub/.."), Some("cg-alt"), "writer.pid", canonical.join("cg-alt/writer.pid")),
            ("padded name", root.clone(), Some(" cg-alt "), "writer.pid", canonical.join("cg-alt/writer.pid")),
            ("missing root", missing.clone(), Some("cg-alt"), "writer.pid", missing.join("cg-alt/writer.pid")),
            ("none", root.clone(), None, "writer.pid", writer_pid_path(&root, "writer.pid")),
            ("blank", root.clone(), Some("  "), "rebuild.pid", writer_pid_path(&root, "rebuild.pid")),
        ];
        for (case, spelling, folder, lock_file, expected) in rows {
            assert_eq!(writer_pid_path_in(&spelling, folder, lock_file), expected, "{case}");
        }
    }
}
