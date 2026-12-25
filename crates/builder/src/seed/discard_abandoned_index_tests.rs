// codechi:test rit
//! Tests of `discard_abandoned_index`. They write real lock files and a real SQLite database, so
//! they are integration tests.

mod integration {
    use std::path::Path;

    use repo_state::git::temp_dir;
    use store::location::database_path;

    use super::super::discard_abandoned_index;
    use super::super::is_abandoned_index_tests::integration::killed_build;
    use super::super::is_unfinished_index_tests::integration::index_with_state;

    /// The entries of `root`'s data folder, sorted, with the database and its SQLite side files named `<db>` once.
    fn data_folder(root: &Path) -> Vec<String> {
        let db = database_path(root);
        let db_name = db.file_name().unwrap().to_string_lossy().into_owned();
        let Ok(entries) = std::fs::read_dir(db.parent().unwrap()) else {
            return Vec::new();
        };
        let mut names: Vec<String> = entries
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .map(|name| if name.starts_with(&db_name) { "<db>".to_string() } else { name })
            .collect();
        names.sort();
        names.dedup();
        names
    }

    /// A killed build whose data folder also holds a `.gitignore` and a folder with a file in it.
    fn killed_build_with_extras(root: &Path) {
        killed_build(root);
        let dir = database_path(root).parent().unwrap().to_path_buf();
        std::fs::write(dir.join(".gitignore"), "*\n").unwrap();
        std::fs::create_dir_all(dir.join("cache")).unwrap();
        std::fs::write(dir.join("cache/entry"), "x").unwrap();
    }

    #[test]
    fn zit_discard_abandoned_index_removes_only_an_unfinished_index() {
        let rows: [(&str, fn(&Path), bool, bool, &[&str]); 4] = [
            ("killed build", killed_build_with_extras, false, true, &[".gitignore", "cache"]),
            ("rebuild held", killed_build_with_extras, true, false, &[".gitignore", "<db>", "cache", "rebuild.pid"]),
            (
                "complete state",
                |root| {
                    killed_build_with_extras(root);
                    index_with_state(root, Some("complete"));
                },
                false,
                false,
                &[".gitignore", "<db>", "cache"],
            ),
            ("no database", |root| std::fs::create_dir_all(root.join(".git")).unwrap(), false, true, &[]),
        ];
        let mut failed = Vec::new();
        for (row, (name, setup, held, expected, kept)) in rows.into_iter().enumerate() {
            let root = temp_dir(&format!("discard-abandoned-{row}"));
            setup(&root);
            let got = (discard_abandoned_index(&root, &|_| held, None), data_folder(&root));
            if got != (expected, kept.iter().map(|name| name.to_string()).collect()) {
                failed.push(format!("{name}: expected ({expected}, {kept:?}), got {got:?}"));
            }
        }
        assert!(failed.is_empty(), "{failed:#?}");
    }
}
