// codechi:test zit
use crate::fixture::{git, TempDir};
use ::builder::{BuilderRequest, BuilderService};
use ::builder_process::BuilderProcessOptions;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_host::housekeeping::run_housekeeping_pass;
use std::path::Path;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

#[test]
fn zit_housekeeping_keeps_a_layered_folder_with_a_current_own_generation() {
    let tmp = TempDir::new("housekeeping-own-generation");
    let main = tmp.path.join("main");
    let zone = tmp.path.join("zone");
    let idle = tmp.path.join("idle");
    let state = tmp.path.join("state");
    std::fs::create_dir_all(&main).unwrap();
    std::fs::write(main.join("main.rs"), "pub fn main_marker() {}\n").unwrap();
    git(&main, &["init", "-q", "-b", "main"]);
    git(&main, &["config", "ccvcslib.trunk", "main"]);
    git(&main, &["add", "."]);
    git(&main, &["commit", "-q", "-m", "main"]);
    for (branch, folder) in [("zone", &zone), ("idle", &idle)] {
        git(&main, &["worktree", "add", "-q", "-b", branch, folder.to_str().unwrap(), "main"]);
        git(&main, &["config", &format!("branch.{branch}.ccvcslibparent"), "main"]);
        let file = format!("{branch}.rs");
        std::fs::write(folder.join(&file), format!("pub fn {branch}_marker() {{}}\n")).unwrap();
        git(folder, &["add", &file]);
        git(folder, &["commit", "-q", "-m", branch]);
    }

    let (tx, _lines) = mpsc::channel();
    let mut options = BuilderProcessOptions::new(state.clone()).service;
    options.home = Some(tmp.path.clone());
    options.send = Arc::new(move |message| {
        let _ = tx.send(message.to_line());
    });
    let service = BuilderService::start(options).unwrap();
    service.handle(BuilderRequest::Ensure {
        id: 1,
        project_path: zone.to_str().unwrap().into(),
        anchor_root: None,
        folder: None,
    });
    let deadline = Instant::now() + Duration::from_secs(600);
    while !matches!(::builder::open_own_layer(&state, &zone, None), Some(Ok(_))) {
        assert!(Instant::now() < deadline, "zone own generation was not published within 600 seconds");
        std::thread::sleep(Duration::from_millis(50));
    }
    service.stop(Duration::from_secs(600));

    assert!(!::store::location::database_path(&zone).exists());
    assert!(!matches!(::builder::open_own_layer(&state, &idle, None), Some(Ok(_))));
    let released = Arc::new(Mutex::new(Vec::new()));
    let hook = released.clone();
    let projects = OpenProjects::new(open_fake_project(), None).with_release_hook_in(Arc::new(
        move |root: &Path, folder: Option<&str>| {
            hook.lock().unwrap().push((root.to_path_buf(), folder.map(str::to_owned)));
        },
    ));
    drop(projects.open(&zone).unwrap());
    drop(projects.open(&idle).unwrap());
    run_housekeeping_pass(&projects, Some(&state), None);
    assert_eq!(projects.roots(), vec![std::fs::canonicalize(&zone).unwrap()]);
    assert_eq!(*released.lock().unwrap(), vec![(std::fs::canonicalize(&idle).unwrap(), None)]);
}
