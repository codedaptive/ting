// codechi:test zut
use super::sibling_copy_source::sibling_copy_source_with;
use ::repo_state::git::temp_dir;
use ::store::location::{database_path, database_path_in};

#[test]
fn sibling_copy_source_checks_the_worktrees_selected_folder() {
    let source = temp_dir("copy-source");
    for (name, folder, expected) in [
        ("empty", None, Some(source.to_path_buf())),
        ("indexed", None, None),
        ("no-source", None, None),
        ("other-folder", Some("cg-alt"), Some(source.to_path_buf())),
        ("named", Some("cg-alt"), None),
    ] {
        let wt = temp_dir(name);
        let child = wt.join("child");
        std::fs::create_dir(&child).unwrap();
        let db = match name {
            "indexed" | "other-folder" => Some(database_path(&wt)),
            "named" => Some(database_path_in(&wt, Some("cg-alt"))),
            _ => None,
        };
        if let Some(file) = db {
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, []).unwrap();
        }
        let result = sibling_copy_source_with(&child.join("."), folder, &|path, selected| {
            assert_eq!(path, child);
            assert_eq!(selected, folder);
            (name != "no-source").then(|| (wt.to_path_buf(), source.to_path_buf()))
        });
        assert_eq!(result, expected, "{name}");
    }
}
