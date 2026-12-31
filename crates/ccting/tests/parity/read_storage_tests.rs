// codechi:test zit
use std::path::{Path, PathBuf};

use crate::done::lineage::storage::read_storage;
use crate::done::lineage::storage::StorageKind::{Generation, Graph, Other, Search};
use crate::lineage_storage_fixtures::{file, step};
use crate::test_dir::TestDir;

fn search_files(index: &Path) -> Result<Vec<PathBuf>, String> {
    if index.ends_with("mirror/state/graphs/z.search.db") {
        Ok(vec![index.to_owned(), index.with_file_name("shard"), index.with_file_name("z.db")])
    } else if index.ends_with("mirror/clone/.ccting/ccting-own-2.search.db") {
        Ok(vec![index.to_owned(), index.with_file_name("ccting-own-2.db"), index.with_file_name("unlisted")])
    } else {
        Err(format!("unexpected search lookup: {}", index.display()))
    }
}

#[test]
fn zut_read_storage() {
    let root = TestDir::new("lineage-storage");
    let files = "state\tgraphs/z.search.db\t7\n\
        clone/.ccting\tccting-own-2.db\t5\n\
        state\tgraphs/z.db\t19\n\
        state\tgraphs/shard\t4\n\
        clone/.ccting\tccting-own-2.search.db\t3\n\
        clone/.ccting\tccting-own-1.db\t8\n\
        state\tgraphs/old.db\t11\n";
    for (path, contents) in [
        ("02-checkout-2/files.tsv", files),
        ("02-checkout-2/folders.tsv", "2\tlevels/1-zone\n1\tclone\n3\tbroken\n4\tmissing\n5\tempty\n6\tguidance\n"),
        ("02-checkout-2/status/5.json", ""),
        ("02-checkout-2/status/6.json", r#"{"message":"guidance"}"#),
        ("01-first-checkout/peak.txt", "unknown\n"),
        ("02-checkout-2/status/2.json", r#"{"indexState":[{"generation":6},{"graph":"z"},{"graph":"a"}]}"#),
        ("02-checkout-2/status/1.json", r#"{"indexState":[{"generation":2},{"graph":"z"},{"graph":"z"},{"graph":"a"}]}"#),
        ("02-checkout-2/status/3.json", "not JSON"),
        ("02-checkout-2/peak.txt", " 93\n"),
        ("01-first-checkout/files.tsv", "clone/.ccting\tlog\t0\n"),
        ("01-first-checkout/folders.tsv", "1\tclone\n"),
        ("01-first-checkout/mirror/clone/.ccting/log", ""),
    ] {
        root.write(&format!("storage/{path}"), contents);
    }
    for line in files.lines() {
        let (area, rest) = line.split_once('\t').unwrap();
        let (name, _) = rest.split_once('\t').unwrap();
        root.write(&format!("storage/02-checkout-2/mirror/{area}/{name}"), "");
    }
    let mut checkout = step("02-checkout-2", vec![
        file("state", "graphs/z.search.db", Some(7), Search),
        file("clone/.ccting", "ccting-own-2.db", Some(5), Generation),
        file("state", "graphs/z.db", Some(19), Graph),
        file("state", "graphs/shard", Some(4), Search),
        file("clone/.ccting", "ccting-own-2.search.db", Some(3), Search),
        file("clone/.ccting", "ccting-own-1.db", Some(8), Other),
        file("state", "graphs/old.db", Some(11), Other),
        file("levels/1-zone/.ccting", "ccting-own-6.db", None, Generation),
        file("state", "graphs/a.db", None, Graph),
    ], Some(93));
    checkout.pins = vec![
        ("a".into(), vec!["clone".into(), "levels/1-zone".into()]),
        ("z".into(), vec!["clone".into(), "levels/1-zone".into()]),
    ];
    checkout.unread = vec!["broken".into(), "empty".into(), "guidance".into(), "missing".into()];
    let mut first = step("01-first-checkout", vec![file("clone/.ccting", "log", Some(0), Other)], None);
    first.unread = vec!["clone".into()];
    for (dir, expected) in [("absent", vec![]), ("storage", vec![first, checkout])] {
        assert_eq!(read_storage(&root.path.join(dir), search_files), Ok(expected), "{dir}");
    }
    for (dir, row) in [
        ("unreadable", None),
        ("missing-field", Some("state\tgraphs/g.db")),
        ("bad-bytes", Some("state\tgraphs/g.db\tx")),
        ("extra-field", Some("state\tgraphs/g.db\t6\textra")),
    ] {
        root.write(&format!("{dir}/01-edit/folders.tsv"), "");
        if let Some(contents) = row {
            root.write(&format!("{dir}/01-edit/files.tsv"), contents);
        }
        let error = read_storage(&root.path.join(dir), search_files).unwrap_err();
        assert!(error.contains(&format!("{dir}/01-edit/files.tsv")), "{error}");
    }
}
