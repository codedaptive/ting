use std::time::Instant;

use ::index::overlay::{catch_up_overlay, sync_base};
use ::index::{index_repo, IndexOptions, NoSearchSink};
use ::repo_state::GitVcs;
use ::store::{LayeredStore, Store};

use crate::support::{git, temp_tree, write};

#[test]
#[ignore = "a measurement: a 300-file move under ten request layers, run by hand in release"]
fn rit_catch_up_move_p90() {
    let tree = temp_tree("catch-up-move-measurement");
    let root = tree.root.join("root");
    for n in 0..300 {
        write(&root, &format!("src/file_{n:03}.rs"), &format!("pub fn file_{n:03}() -> u32 {{ {n} }}\n"));
    }
    git(&root, &["init", "-q"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "root"]);
    let vcs = GitVcs::default();
    let options = IndexOptions { git: Some(&vcs), resolve: true, ..IndexOptions::default() };
    let base = Store::open_writer(&tree.root.join("root.db")).unwrap();
    let built = index_repo(&root, &base, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(built.success && built.files_indexed >= 300, "{built:?}");

    let zone = tree.root.join("zone");
    git(&tree.root, &["clone", "-q", root.to_str().unwrap(), zone.to_str().unwrap()]);
    write(&zone, "src/zone.rs", "pub fn zone() {}\n");
    git(&zone, &["add", "."]);
    git(&zone, &["commit", "-q", "-m", "zone"]);
    let zone_db = tree.root.join("zone.db");
    let (layer, result) = catch_up_overlay(&zone_db, &|| Ok(Box::new(Store::open_reader(base.path()).unwrap())),
        &vcs, &zone, &options, &mut |_| {}, None).unwrap();
    assert!(result.unwrap().success);
    drop(layer);

    let mut requests = Vec::new();
    for n in 0..10 {
        let folder = tree.root.join(format!("request-{n}"));
        let db = tree.root.join(format!("request-{n}.db"));
        git(&tree.root, &["clone", "-q", zone.to_str().unwrap(), folder.to_str().unwrap()]);
        write(&folder, "src/request.rs", &format!("pub fn request_{n}() {{}}\n"));
        git(&folder, &["add", "."]);
        git(&folder, &["commit", "-q", "-m", "request"]);
        let reader = || LayeredStore::open_reader(&zone_db, Box::new(Store::open_reader(base.path()).unwrap())).unwrap();
        let (layer, result) = catch_up_overlay(&db, &|| Ok(Box::new(reader())), &vcs, &folder,
            &options, &mut |_| {}, None).unwrap();
        assert!(result.unwrap().success);
        drop(layer);
        requests.push((folder, db));
    }

    let old_hash = base.file_by_path("src/file_000.rs").unwrap().unwrap().content_hash;
    for n in 0..300 {
        write(&root, &format!("src/file_{n:03}.rs"), &format!("pub fn file_{n:03}() -> u32 {{ {} }}\n", n + 1));
    }
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "move root"]);
    assert!(sync_base(&root, &base, &mut None, &vcs, &options, &mut |_| {}, None).unwrap().success);
    git(&zone, &["fetch", "-q", "origin"]);
    git(&zone, &["rebase", "-q", "origin/main"]);
    let (layer, result) = catch_up_overlay(&zone_db, &|| Ok(Box::new(Store::open_reader(base.path()).unwrap())),
        &vcs, &zone, &options, &mut |_| {}, None).unwrap();
    assert!(result.is_some_and(|r| r.success));
    drop(layer);

    let mut timings = Vec::new();
    let mut checked_request = None;
    for (folder, db) in requests {
        git(&folder, &["fetch", "-q", "origin"]);
        git(&folder, &["rebase", "-q", "origin/main"]);
        let reader = || LayeredStore::open_reader(&zone_db, Box::new(Store::open_reader(base.path()).unwrap())).unwrap();
        let started = Instant::now();
        let (layer, result) = catch_up_overlay(&db, &|| Ok(Box::new(reader())), &vcs, &folder,
            &options, &mut |_| {}, None).unwrap();
        timings.push(started.elapsed().as_secs_f64());
        assert!(result.is_some_and(|r| r.success));
        if checked_request.is_none() {
            checked_request = Some((folder, layer));
        }
    }
    let (folder, layer) = checked_request.unwrap();
    let cold = Store::open_writer(&tree.root.join("measurement-cold.db")).unwrap();
    assert!(index_repo(&folder, &cold, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    let moved_hash = cold.file_by_path("src/file_000.rs").unwrap().unwrap().content_hash;
    assert_ne!(moved_hash, old_hash);
    assert_eq!(layer.file_by_path("src/file_000.rs").unwrap().unwrap().content_hash, moved_hash);
    timings.sort_by(f64::total_cmp);
    let p90 = timings[(timings.len() * 9).div_ceil(10) - 1];
    println!("request catch-up seconds: {timings:?}; p90 {p90:.3}s");
    assert!(p90 <= 10.0, "p90 {p90:.3}s exceeds 10s");
}
