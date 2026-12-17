use host_lock_rebuild::*;
use shared::test_pids::dead_pid;
use shared::test_support::TempDir;
use std::fs;
use store_location::database_path_in;
use store_handle::Store;
use graph_data::StoreBatch;

#[test]
fn only_another_live_rebuild_in_the_requested_folder_counts() {
    let tmp = TempDir::new("progress");
    fs::create_dir(tmp.join("named")).unwrap();
    for (pid, expected) in [(std::process::id(), false), (dead_pid(), false), (1, true)] {
        fs::write(
            tmp.join("named/rebuild.pid"),
            format!(r#"{{"pid":{pid},"mode":"rebuild"}}"#),
        )
        .unwrap();
        assert_eq!(is_rebuild_in_progress_in(&tmp.path, Some("named")), expected);
        assert!(!is_rebuild_in_progress_in(&tmp.path, None));
    }
}

#[test]
fn a_rebuild_over_a_finished_job_can_still_serve_the_index() {
    let tmp = TempDir::new("first-build");
    let folder = Some("named");
    let db = database_path_in(&tmp.path, folder);
    fs::create_dir(tmp.join("named")).unwrap();
    let fence = tmp.join("named/rebuild.pid");
    fs::write(&fence, r#"{"pid":1,"mode":"rebuild"}"#).unwrap();
    let status = || rebuild_in_progress_in(&tmp.path, folder);
    assert_eq!(status(), Some(RebuildInProgress::FirstBuild));
    let writer = Store::open_writer(&db).unwrap();
    writer.begin_index_job(1000).unwrap();
    assert_eq!(status(), Some(RebuildInProgress::FirstBuild));
    writer.finish_index_job(&StoreBatch::default(), &[], 1000).unwrap();
    writer.close().unwrap();
    assert_eq!(status(), Some(RebuildInProgress::OverFinishedIndex));
    fs::remove_file(fence).unwrap();
    assert_eq!(status(), None);
}
