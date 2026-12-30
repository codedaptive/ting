// codechi:test zit
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use persistence_kit::{SchemaDeclaration, Storage};
use ::store::schema::STORE_KIT_ID;
use ::store::Store;
#[cfg(not(windows))]
use ::store::StoreBatch;

use crate::kit_handle::kit;
#[cfg(windows)]
use crate::kit_handle::snapshot;
use crate::temp_dir::TempDir;
#[cfg(not(windows))]
use crate::{kit_handle::shm_path, rows::file, wal_heal::wal_len};

#[test]
fn older_format_reader_child() {
    let Some(path) = std::env::var_os("CCTING_OLDER_FORMAT_READER_PATH") else { return };
    let storage = kit(Path::new(&path));
    assert_eq!(storage.current_schema_version_for(STORE_KIT_ID).unwrap(), 14);
    println!("ready");
    std::io::stdout().flush().unwrap();
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).unwrap();
    #[cfg(windows)]
    assert_eq!(storage.current_schema_version_for(STORE_KIT_ID).unwrap(), 14);
    drop(storage);
    println!("closed");
    std::io::stdout().flush().unwrap();
}

fn read_until(reader: &mut impl BufRead, expected: &str, output: &mut String) {
    loop {
        let mut line = String::new();
        assert!(reader.read_line(&mut line).unwrap() > 0, "child ended before {expected}: {output}");
        let found = line.trim().ends_with(expected);
        output.push_str(&line);
        if found { break; }
    }
}

#[test]
fn rebuild_with_older_format_reader_open() {
    let case = "older format rebuild";
    let dir = TempDir::new("older-format-stale-reader");
    let path = dir.index();
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let seed = kit(&path);
    seed.open(&SchemaDeclaration::new(STORE_KIT_ID, 14, vec![])).unwrap();
    drop(seed);
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "older_format_rebuild_stale_reader::older_format_reader_child", "--nocapture", "--test-threads=1"])
        .env("CCTING_OLDER_FORMAT_READER_PATH", &path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut output = String::new();
    read_until(&mut stdout, "ready", &mut output);

    #[cfg(unix)]
    let inode = {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(&path).unwrap().ino()
    };
    #[cfg(not(windows))]
    let writer = {
        assert!(matches!(Store::open_writer(&path), Err(::store::StoreError::SchemaVersion { found: 14, expected: ::store::schema::STORE_SCHEMA_VERSION })), "{case}: older format refused");
        ::store::location::remove_database_files(&path).unwrap();
        let writer = Store::open_writer(&path).unwrap();
        assert_eq!(writer.schema_version().unwrap(), ::store::schema::STORE_SCHEMA_VERSION, "{case}: rebuilt version");
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_ne!(std::fs::metadata(&path).unwrap().ino(), inode, "{case}: file recreated");
        }
        for name in ["a.rs", "b.rs"] {
            writer.write_batch(&StoreBatch { files: &[file(name, "h")], ..Default::default() }).unwrap();
        }
        assert!(wal_len(&path) > 0, "{case}: WAL before stale close");
        writer
    };
    #[cfg(windows)]
    {
        let before = snapshot(&path);
        assert!(matches!(Store::open_writer(&path), Err(::store::StoreError::SchemaVersion { found: 14, expected: ::store::schema::STORE_SCHEMA_VERSION })), "{case}: older format refused");
        let after = snapshot(&path);
        assert_eq!(after.0, before.0, "{case}: folder entries unchanged");
        assert_eq!(after.1, before.1, "{case}: database bytes unchanged");
        assert_eq!(after.2, before.2, "{case}: WAL bytes unchanged");
        assert_eq!(after.3, before.3, "{case}: SHM length unchanged");
    }

    writeln!(child.stdin.take().unwrap()).unwrap();
    read_until(&mut stdout, "closed", &mut output);
    stdout.read_to_string(&mut output).unwrap();
    assert!(child.wait().unwrap().success(), "{case}: child failed: {output}");
    assert!(output.contains("1 passed"), "{case}: exact child did not pass: {output}");

    #[cfg(not(windows))]
    {
        assert!(wal_len(&path) > 0, "{case}: replacement WAL after stale close");
        assert!(shm_path(&path).exists(), "{case}: replacement SHM after stale close");
        let reader = Store::open_reader(&path).unwrap();
        for name in ["a.rs", "b.rs"] {
            assert_eq!(reader.file_by_path(name).unwrap(), Some(file(name, "h")), "{case}: {name}");
        }
        assert!(persistence_kit::estate_migration::assert_integrity(&path, None).is_ok(), "{case}: integrity");
        drop(writer);
    }
}
