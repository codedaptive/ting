// codechi:test zit
use super::BuilderRequest;
use crate::registry::ProjectKind;

#[test]
fn every_op_gives_its_id() {
    let requests = [
        BuilderRequest::Ensure { id: 1, project_path: "/p".into(), anchor_root: None, folder: None },
        BuilderRequest::CaughtUp { id: 2, root: "/p".into(), folder: None },
        BuilderRequest::Sync { id: 3, root: "/p".into(), folder: None },
        BuilderRequest::Release { id: 4, root: "/p".into(), folder: None },
        BuilderRequest::SeedWorktree { id: 5, project_path: "/p".into(), folder: None },
        BuilderRequest::SyncPaths { id: 6, root: "/p".into(), paths: vec!["src/a.rs".into()], folder: None },
        BuilderRequest::Register { id: 7, root: "/p".into(), base: "/b".into(), kind: ProjectKind::Overlay, folder: None },
        BuilderRequest::CatchUpLayer { id: 8, root: "/p".into(), timeout_ms: 50, folder: None },
        BuilderRequest::CatchUpStart { id: 15, root: "/p".into(), folder: None },
        BuilderRequest::LayerState { id: 16, root: "/p".into(), folder: None, ask: false },
        BuilderRequest::Init { id: 13, root: "/p".into(), folder: None },
        BuilderRequest::Index { id: 10, root: "/p".into(), folder: None, quiet: false },
        BuilderRequest::RemoveIndex { id: 12, root: "/p".into(), folder: None },
    ];
    let ids: Vec<u64> = requests.iter().map(BuilderRequest::id).collect();
    assert_eq!(ids, [1, 2, 3, 4, 5, 6, 7, 8, 15, 16, 13, 10, 12]);
}

#[test]
fn clean_up_queue_gives_its_id() {
    assert_eq!(BuilderRequest::CleanUpQueue { id: 9 }.id(), 9);
}

#[test]
fn queue_empty_gives_its_id() {
    assert_eq!(BuilderRequest::QueueEmpty { id: 14 }.id(), 14);
}

#[test]
fn run_maintenance_gives_its_id() {
    assert_eq!(BuilderRequest::RunMaintenance { id: 11 }.id(), 11);
}
