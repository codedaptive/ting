// codechi:test zit

use super::foreign_index_refusal;
use repo_state::git::temp_dir;
use std::fs;
use store::location::database_path_in;

#[test]
fn foreign_index_refusal_names_only_a_foreign_file() {
    struct Row {
        name: &'static str,
        data_folder: Option<&'static str>,
        content: Option<&'static str>,
        refused: bool,
    }
    let rows = [
        Row { name: "no file", data_folder: None, content: None, refused: false },
        Row { name: "an empty file", data_folder: None, content: Some(""), refused: false },
        Row { name: "junk in the default folder", data_folder: None, content: Some("hello"), refused: true },
        Row { name: "junk in a named folder", data_folder: Some("cg-alt"), content: Some("hello"), refused: true },
    ];
    for row in rows {
        let root = temp_dir("foreign-index-refusal");
        let db = database_path_in(&root, row.data_folder);
        if let Some(content) = row.content {
            fs::create_dir_all(db.parent().unwrap()).unwrap();
            fs::write(&db, content).unwrap();
        }
        let refusal = foreign_index_refusal(&root, row.data_folder, "index");
        assert_eq!(refusal.is_some(), row.refused, "{}: {refusal:?}", row.name);
        if let Some(message) = refusal {
            assert!(message.contains(&db.display().to_string()), "{}: {message}", row.name);
        }
    }
}
