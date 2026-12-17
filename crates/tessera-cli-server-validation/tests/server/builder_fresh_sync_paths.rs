//! Named-path sync through the server's real on-demand builder.

#![cfg(unix)]

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ::tool_protocol::{PathsSync, RefusalReason, RefusedPath};
use tool_protocol::FreshSync;
use server_host_builder::BuilderOnDemand;
use builder_protocol::EnsureOutcome;
use ::server_host_session::builder::BuilderFreshSync;
use server_builder_api::ProjectBuilder;
use ::store_location::database_path;
use ::store_handle::Store;

use crate::fixture::{init_repo, TempDir};

#[cfg(unix)]
pub(crate) fn zit_fresh_sync_paths_passes_through_the_builder_result() {
    let temp = TempDir::new("fresh-sync-paths");
    let repo = init_repo(&temp.path.join("repo"));
    let state = temp.path.join("state");
    std::fs::create_dir_all(repo.join("ignored")).unwrap();
    std::fs::write(repo.join("ignored/skip.rs"), "pub fn ignored() {}\n").unwrap();
    std::fs::write(repo.join("ccting.json"), r#"{"exclude":["ignored/"]}"#).unwrap();
    std::fs::write(repo.join("README.txt"), "not source\n").unwrap();
    let store = Store::open_writer(&database_path(&repo)).unwrap();
    ::index_build::index_repo(&repo, &store, &::index_types::IndexOptions::default(), &mut ::index_search::NoSearchSink, &mut |_| {}, None).unwrap();
    store.close().unwrap();

    // The builder runs with its watcher off, so the named job is the only one that syncs the two edits and its
    // `changed` counts them. With the watcher on, a burst of two paths is emitted after the watcher's quick window
    // (at most 300 ms) however long the full debounce is; when the named request reaches the builder's queue later than that, as on a
    // loaded machine, the watcher's own `watch-sync` job runs first, indexes both edits, and the named job counts 0.
    let launcher = Path::new(env!("CARGO_BIN_EXE_ccting-accept-builder"));
    let _state_guard = crate::process::State::new(&state);
    let builder = Arc::new(BuilderOnDemand::new(launcher, &state));
    let running = crate::running_builder::RunningBuilder(builder.clone());
    assert_eq!(builder.ensure(&repo, &repo), EnsureOutcome::Ready { root: repo.to_string_lossy().into_owned() });

    // Ensure returns after the hold opens, so wait for its initial catch-up before editing.
    let deadline = Instant::now() + Duration::from_secs(60);
    let catch_up = format!(" job end catch-up {} ok", repo.display());
    while !std::fs::read_to_string(state.join("builder.log")).unwrap_or_default().lines().any(|line| line.ends_with(&catch_up)) {
        assert!(Instant::now() < deadline, "initial catch-up did not finish");
        std::thread::sleep(Duration::from_millis(25));
    }

    std::fs::write(repo.join("src/app/main.ts"), "export const x = 2;\n").unwrap();
    std::fs::write(repo.join("src/app/new.ts"), "export const y = 3;\n").unwrap();
    let fresh = BuilderFreshSync::new(builder.clone());
    let sync: &dyn FreshSync = &fresh;
    let result = sync.sync_paths(&repo, &[
        "src/app/new.ts".into(),
        "../outside.rs".into(),
        "src/app/main.ts".into(),
        "README.txt".into(),
        "src/app/new.ts".into(),
        "ignored/skip.rs".into(),
    ]);
    drop(running);
    let job_log = std::fs::read_to_string(state.join("builder.log")).unwrap_or_default();
    assert_eq!(result, Ok(PathsSync {
        accepted: vec!["src/app/main.ts".into(), "src/app/new.ts".into()],
        refused: vec![
            RefusedPath { path: "../outside.rs".into(), reason: RefusalReason::OutsideRoot },
            RefusedPath { path: "README.txt".into(), reason: RefusalReason::NotIndexable },
            RefusedPath { path: "ignored/skip.rs".into(), reason: RefusalReason::Ignored },
        ],
        changed: 2,
    }), "builder.log:\n{job_log}");
}
