// codechi:test zit

use std::time::Duration;

use super::super::builder_test_support::{default_key, indexed_repo, repo, service_with};
use super::super::BuilderRequest;
use crate::registry::{register_project, ProjectKind, RegisterOptions};

#[test]
fn zit_an_open_waiting_on_another_writers_build_stops_at_its_deadline_without_a_builder_exit() {
    let base = indexed_repo("open-prior-build-deadline-base");
    let overlay = repo("open-prior-build-deadline-overlay");
    let (service, recorded) = service_with("open-prior-build-deadline", |opts| {
        opts.timing.catch_up_deadline = Duration::from_millis(200);
        opts.timing.deadline_grace = Duration::from_secs(2);
    });
    register_project(&recorded.options.state_dir, &overlay, &RegisterOptions {
        kind: Some(ProjectKind::Overlay),
        base: Some(base.to_string_lossy().into_owned()),
        ..Default::default()
    }).unwrap();
    let root = std::fs::canonicalize(&overlay).unwrap().to_string_lossy().into_owned();
    let key = default_key(&root);
    service.0.shared.lock().building.insert(key.clone());

    service.handle(BuilderRequest::Ensure {
        id: 1, project_path: root.clone(), anchor_root: None, folder: None,
    });
    let expected = format!(" job end open {root} failed: open job stopped at its deadline of 200 ms (CCTING_CATCH_UP_DEADLINE_MS)");
    let arrived = recorded.jobs.wait_for_within(Duration::from_secs(20), |lines| {
        lines.iter().any(|line| line.contains(&expected))
    });
    let lines = recorded.jobs.all();
    let deadline_exit = service.deadline_exit();
    let failure = service.0.shared.lock().layer_failures.get(&key).cloned();

    service.0.shared.lock().building.remove(&key);
    service.0.shared.notify();
    drop(service);

    assert!(arrived, "expected {expected:?}; job lines: {lines:?}; builder exit: {deadline_exit:?}");
    assert!(lines.iter().any(|line| line.contains(&expected)), "job lines: {lines:?}");
    assert!(deadline_exit.is_none(), "builder exit: {deadline_exit:?}");
    assert_eq!(failure, Some(format!("open of {root} stopped at its deadline; the next open resumes the layer")));
}
