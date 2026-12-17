//! Commands during a first build answer with the building note.

use crate::cli_server::Server;
use crate::process_slot::process_slot;
use crate::repo::Repo;
use std::process::Stdio;
use std::time::{Duration, Instant};

pub(crate) fn zit_a_command_during_a_first_build_answers_the_building_note() {
    let _slot = process_slot(false);
    let fixture = Repo::new("first-build-note");
    let root = fixture.repo();
    std::fs::write(root.join("src/auth.ts"), "export function util() {}\n").unwrap();
    let server = Server::outside_root();
    let mut init = crate::process::ManagedChild(server.command(&root).args(["init", "-y"]).arg(&root)
        .env("CCTING_BUILDER_COLD_BUILD_DELAY_MS", "3600000")
        .stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap());
    let deadline = Instant::now() + Duration::from_secs(60);
    let lock = loop {
        if let Some(lock) = ::host_lock_writer::read_writer_lock(&root, ::host_lock_rebuild::REBUILD_LOCK_FILE) {
            if lock.mode == "cold-build" && !::store_location::is_initialized_in(&root, None) {
                break Some(lock);
            }
        }
        if init.wait_for_exit(Duration::ZERO).is_some() || Instant::now() >= deadline { break None; }
        std::thread::sleep(Duration::from_millis(20));
    };
    let rows: &[&[&str]] = &[
        &["affected", "src/auth.ts"],
        &["status"],
        &["explore", "util"],
        &["node", "util"],
    ];
    let outputs: Vec<_> = if lock.is_some() {
        rows.iter().map(|args| server.command(&root).args(*args).output().unwrap()).collect()
    } else {
        Vec::new()
    };
    drop(init);
    let lock = lock.expect("first build did not park with an uninitialized index");
    assert_eq!(lock.root.as_deref(), Some(root.to_str().unwrap()));
    let note = format!("Ting is building the index for {}", root.display());
    let failures: Vec<_> = rows.iter().zip(outputs).filter_map(|(args, output)| {
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        if output.status.code() == Some(0) && stdout.contains(&note)
            && !stderr.contains("not initialized") && !stderr.contains("isn't available")
            && !stderr.contains("An index rebuild") {
            None
        } else {
            Some(format!("{args:?}: expected exit 0, {note:?} on stdout and no rebuild warning; got {:?}, stdout {stdout:?}, stderr {stderr:?}", output.status.code()))
        }
    }).collect();
    assert!(failures.is_empty(), "building-note assertions:\n{}", failures.join("\n"));
}

pub(crate) fn zit_a_command_during_the_body_of_a_first_build_answers_the_building_note() {
    let _slot = process_slot(false);
    let fixture = Repo::new("first-build-body-note");
    let root = fixture.repo();
    std::fs::write(root.join("src/auth.ts"), "export function util() {}\n").unwrap();
    let store = ::store_handle::Store::open_writer(&::store_location::database_path(&root)).unwrap();
    store.begin_index_job(1000).unwrap();
    assert_eq!(store.write_count().unwrap(), 0);
    store.close().unwrap();
    assert!(matches!(
        ::host_lock_writer::try_acquire_writer_lock(&root, "cold-build", ::host_lock_rebuild::REBUILD_LOCK_FILE).unwrap(),
        ::host_lock_writer::WriterAcquire::Acquired { .. }
    ));
    let server = Server::outside_root();
    let rows: &[&[&str]] = &[
        &["affected", "src/auth.ts"],
        &["status"],
        &["explore", "util"],
        &["node", "util"],
    ];
    let note = format!("Ting is building the index for {}", root.display());
    let failures: Vec<_> = rows.iter().filter_map(|args| {
        let output = server.command(&root).args(*args).output().unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        if output.status.code() == Some(0) && stdout.contains(&note)
            && !stderr.contains("not initialized") && !stderr.contains("isn't available")
            && !stderr.contains("An index rebuild") {
            None
        } else {
            Some(format!("{args:?}: expected exit 0, {note:?} on stdout and no rebuild warning; got {:?}, stdout {stdout:?}, stderr {stderr:?}", output.status.code()))
        }
    }).collect();
    ::host_lock_writer::release_writer_lock(&root, ::host_lock_rebuild::REBUILD_LOCK_FILE);
    assert!(failures.is_empty(), "building-note assertions:\n{}", failures.join("\n"));
}
