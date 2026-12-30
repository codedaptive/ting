// codechi:test zit
use super::overlay_layer_reads::{overlay_layer_reads as read_overlay_layer, OverlayLayer};
use crate::engine::Engine;
use ::builder::registry::{register_project, ProjectKind, RegisterOptions};
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::{LayerState, QueuePlace, ToolRegistry};
use ::shared::test_repo::TempDir;

#[test]
fn overlay_layer_reads() {
    let base = TempDir::new("overlay-layer-base");
    let layer = TempDir::new("overlay-layer-root");
    let registry = TempDir::new("overlay-layer-registry");
    let options = RegisterOptions {
        base: Some(base.path.display().to_string()),
        kind: Some(ProjectKind::Overlay),
        ..Default::default()
    };
    register_project(&registry.path, &layer.path, &options).unwrap();
    let queued = Some(QueuePlace::Queued { jobs_ahead: 1, cold_builds_ahead: 0 });
    for (row, overlay, ensuring, reads, expected) in [
        (
            "builder state passes through",
            true,
            false,
            (Some(LayerState::Running), None, vec!["indexSync"]),
            (OverlayLayer::Unknown, (Some(LayerState::Running), None, vec!["indexSync"])),
        ),
        (
            "no overlay on disk passes through",
            false,
            false,
            (None, None, vec!["layerBuild", "indexSync"]),
            (OverlayLayer::Unknown, (None, None, vec!["layerBuild", "indexSync"])),
        ),
        (
            "unbuilt overlay with nothing queued is building",
            true,
            false,
            (None, None, vec![]),
            (OverlayLayer::Unbuilt { building: true }, (None, None, vec![])),
        ),
        (
            "unbuilt overlay with a late read is not building",
            true,
            false,
            (None, None, vec!["layerBuild"]),
            (OverlayLayer::Unbuilt { building: false }, (None, None, vec!["layerBuild"])),
        ),
        (
            "unbuilt overlay being ensured is queued",
            true,
            true,
            (None, None, vec!["layerBuild", "indexSync"]),
            (OverlayLayer::Unbuilt { building: false }, (Some(LayerState::Queued), None, vec!["indexSync"])),
        ),
        (
            "unbuilt overlay in the queue is queued",
            true,
            false,
            (None, queued.clone(), vec!["layerBuild"]),
            (OverlayLayer::Unbuilt { building: false }, (Some(LayerState::Queued), queued, vec![])),
        ),
    ] {
        let mut engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
        if overlay {
            engine.state_dir = Some(registry.path.clone());
        }
        if ensuring {
            engine.ensures_started.lock().unwrap().insert((layer.path.clone(), None));
        }
        assert_eq!(read_overlay_layer(&engine, &layer.path, None, reads), expected, "{row}");
    }
}
