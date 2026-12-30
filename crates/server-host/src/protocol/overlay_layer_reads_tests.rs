// codechi:test zit
use super::overlay_layer_reads::{overlay_layer_reads as read_overlay_layer, OverlayLayer};
use crate::engine::Engine;
use ::shared::test_repo::{git, init_repo};
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::{LayerState, QueuePlace, ToolRegistry};
use ::shared::test_repo::TempDir;

#[test]
fn overlay_layer_reads() {
    let base = TempDir::new("overlay-layer-base");
    let layer = TempDir::new("overlay-layer-root");
    let registry = TempDir::new("overlay-layer-registry");
    init_repo(&base.path);
    git(&base.path, &["branch", "-M", "main"]);
    git(&base.path, &["config", "ccvcslib.trunk", "main"]);
    git(&base.path, &["worktree", "add", "-q", "-b", "zone", layer.path.to_str().unwrap(), "main"]);
    git(&base.path, &["config", "branch.zone.ccvcslibparent", "main"]);
    let queued = Some(QueuePlace::Queued { jobs_ahead: 1, cold_builds_ahead: 0 });
    for (row, overlay, reads, expected) in [
        (
            "builder state passes through",
            true,
            (Some(LayerState::Running), None, vec!["indexSync"]),
            (OverlayLayer::Unknown, (Some(LayerState::Running), None, vec!["indexSync"])),
        ),
        (
            "no overlay on disk passes through",
            false,
            (None, None, vec!["layerBuild", "indexSync"]),
            (OverlayLayer::Unknown, (None, None, vec!["layerBuild", "indexSync"])),
        ),
        (
            "unbuilt overlay with nothing queued is building",
            true,
            (None, None, vec![]),
            (OverlayLayer::Unbuilt { building: true }, (None, None, vec![])),
        ),
        (
            "unbuilt overlay with a late read is not building",
            true,
            (None, None, vec!["layerBuild"]),
            (OverlayLayer::Unbuilt { building: false }, (None, None, vec!["layerBuild"])),
        ),
        (
            "queued overlay keeps unrelated late reads",
            true,
            (None, queued.clone(), vec!["layerBuild", "indexSync"]),
            (OverlayLayer::Unbuilt { building: false }, (Some(LayerState::Queued), queued.clone(), vec!["indexSync"])),
        ),
        (
            "unbuilt overlay in the queue is queued",
            true,
            (None, queued.clone(), vec!["layerBuild"]),
            (OverlayLayer::Unbuilt { building: false }, (Some(LayerState::Queued), queued, vec![])),
        ),
    ] {
        let mut engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
        if overlay {
            engine.state_dir = Some(registry.path.clone());
        }
        assert_eq!(read_overlay_layer(&engine, &layer.path, None, reads), expected, "{row}");
    }
}
