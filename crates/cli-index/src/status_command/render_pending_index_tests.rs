// codechi:test zut
use super::render_pending_index::render_pending_index;
use cli_support::ASCII_GLYPHS;
use serde_json::{Value, json};
use server_core::protocol::{LayerState, QueuePlace};
use std::path::Path;

#[test]
fn pending_index_has_only_identity_and_job() {
    let queued = QueuePlace::Queued { jobs_ahead: 3, cold_builds_ahead: 0 };
    let failed = LayerState::Failed { message: "boom".into() };
    for (layer, line, fields) in [
        (None, concat!("[!] Index is being rebuilt or removed: incomplete-index until that job finishes\n",
            "[!] May be missing edges: the index's last build or sync did not finish in /r, and a sync is finishing it"),
            json!({"indexJob":"rebuildingOrRemoving", "completeness":{
                "complete":false, "reasons":[{"kind":"incomplete-index",
                    "detail":"the index's last build or sync did not finish in /r, and a sync is finishing it"}]
            }})),
        (Some((&LayerState::Queued, Some(&queued))), "[i] Layer build: queued, 3 jobs ahead",
            json!({"layerBuild":{"state":"queued","queuePlace":3}})),
        (Some((&LayerState::Running, None)), "[i] Layer build: building", json!({"layerBuild":{"state":"running"}})),
        (Some((&failed, None)), "[ERR] Layer build: failed: boom", json!({"layerBuild":{"state":"failed","message":"boom"}})),
        (Some((&LayerState::OlderFormat, None)), "[!] older format: rebuilt on the next open",
            json!({"indexJob":"olderFormat"})),
        (Some((&LayerState::OlderFormat, Some(&queued))), "[!] older format: rebuild queued, place 3",
            json!({"indexJob":"olderFormat", "queuePlace":3})),
    ] {
        let render = |json| {
            let mut out = Vec::new();
            render_pending_index(Path::new("/r"), Path::new("/r/.custom"), layer, json, &ASCII_GLYPHS, &mut out).unwrap();
            String::from_utf8(out).unwrap()
        };
        assert_eq!(render(false), format!("\nTing Status\n\nProject: /r\n{line}\n"));
        let mut expected = json!({"initialized":true, "version":env!("CARGO_PKG_VERSION"),
            "projectPath":"/r", "indexPath":"/r/.custom"});
        expected.as_object_mut().unwrap().extend(fields.as_object().unwrap().clone());
        let report = render(true);
        assert_eq!(report.lines().count(), 1);
        assert_eq!(serde_json::from_str::<Value>(&report).unwrap(), expected);
    }
}
