// codechi:test zit
mod integration {
    use super::super::{database_path, has_foreign_db_file, has_key_refused_db_file};
    use crate::test_dir::TestDir;

    #[test]
    fn zit_distinguishes_key_refusal_from_plain_foreign_and_other_files() {
        let mut plain_foreign = b"SQLite format 3\0".to_vec();
        plain_foreign.resize(4096, 0);
        let cases = [
            ("short junk", Some(b"hello".to_vec()), false, true, Some(true)),
            ("long junk", Some(vec![b'x'; 4096]), false, true, Some(true)),
            ("plain foreign", Some(plain_foreign), false, false, Some(true)),
            ("good store", None, true, false, None),
            ("missing", None, false, false, None),
            ("empty", Some(vec![]), false, false, None),
        ];

        for (name, contents, good_store, key_refused, foreign) in cases {
            let root = TestDir::new("key-refused");
            let path = database_path(root.path());
            if let Some(bytes) = &contents {
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(&path, bytes).unwrap();
            } else if good_store {
                drop(crate::Store::open_writer(&path).unwrap());
            }

            let folder = if path.parent().unwrap().exists() {
                path.parent().unwrap()
            } else {
                root.path()
            };
            let entries = |folder: &std::path::Path| {
                let mut names: Vec<_> = std::fs::read_dir(folder)
                    .unwrap()
                    .map(|entry| entry.unwrap().file_name())
                    .collect();
                names.sort();
                names
            };
            let before = entries(folder);
            assert_eq!(has_key_refused_db_file(root.path()), key_refused, "{name}");
            if let Some(expected) = foreign {
                assert_eq!(has_foreign_db_file(root.path()), expected, "{name}");
            }
            if key_refused || name == "missing" {
                assert_eq!(entries(folder), before, "{name}: directory entries changed");
            }
            if let Some(bytes) = contents {
                assert_eq!(std::fs::read(&path).unwrap(), bytes, "{name}: file changed");
            } else if !good_store {
                assert!(!path.exists(), "{name}: database was created");
                assert!(!path.parent().unwrap().exists(), "{name}: directory was created");
            }
        }
    }
}
