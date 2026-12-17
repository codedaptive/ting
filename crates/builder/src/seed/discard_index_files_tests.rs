// codechi:test rit
//! Tests of `discard_index_files`: a real data folder in a temp root.

use super::discard_index_files;
use host_lock::writer::{REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use repo_state::git::temp_dir;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use store::location::{database_path, database_path_in, DATABASE_FILENAME};

fn names(dir: &Path) -> BTreeSet<String> {
    fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect()
}

#[test]
fn discard_index_files_keeps_the_locks_and_gitignore() {
    struct Row {
        name: &'static str,
        folder: Option<&'static str>,
        indexed: bool,
        left: &'static [&'static str],
    }
    let rows = [
        Row { name: "an index", folder: None, indexed: true, left: &[".gitignore", "rebuild.pid", "writer.pid"] },
        Row { name: "an index in a named folder", folder: Some("cg-alt"), indexed: true, left: &[".gitignore", "rebuild.pid", "writer.pid"] },
        Row { name: "no index", folder: None, indexed: false, left: &[".gitignore", "rebuild.pid", "stray", "writer.pid"] },
    ];
    for row in rows {
        let root = temp_dir("discard-index-files");
        let db = row.folder.map_or_else(|| database_path(&root), |name| database_path_in(&root, Some(name)));
        let data = db.parent().unwrap().to_path_buf();
        fs::create_dir_all(data.join("sidecar")).unwrap();
        fs::write(data.join("sidecar").join("part"), "s").unwrap();
        fs::write(data.join(".gitignore"), "*\n").unwrap();
        fs::write(data.join(WRITER_LOCK_FILE), "writer record").unwrap();
        fs::write(data.join(REBUILD_LOCK_FILE), "rebuild record").unwrap();
        if row.indexed {
            fs::write(&db, "index").unwrap();
            fs::write(data.join(format!("{DATABASE_FILENAME}-wal")), "wal").unwrap();
        } else {
            fs::remove_dir_all(data.join("sidecar")).unwrap();
            fs::write(data.join("stray"), "x").unwrap();
        }
        assert_eq!(discard_index_files(&root, row.folder).map_err(|e| e.kind()), Ok(()), "{}", row.name);
        let left: BTreeSet<String> = row.left.iter().map(|name| name.to_string()).collect();
        assert_eq!(names(&data), left, "{}", row.name);
        assert_eq!(fs::read_to_string(data.join(WRITER_LOCK_FILE)).unwrap(), "writer record", "{}", row.name);
        assert_eq!(fs::read_to_string(data.join(REBUILD_LOCK_FILE)).unwrap(), "rebuild record", "{}", row.name);
    }
}
