// codechi:test zut
use super::render_layer_build::render_layer_build;
use cli_support::ASCII_GLYPHS;
use serde_json::{Value, json};
use server_core::protocol::{LayerState::*, QueuePlace};

#[test]
fn layer_build_text_and_json() {
    for (state, place, line, build) in [
        (Queued, None, "Layer build: queued", json!({"state":"queued"})),
        (Queued, Some(QueuePlace::Queued { jobs_ahead: 1, cold_builds_ahead: 0 }), "Layer build: queued, 1 job ahead",
            json!({"state":"queued","queuePlace":1})),
        (Waiting { message: "the index of /r is being closed".into() }, None,
            "[i] Layer build: waiting: the index of /r is being closed", json!({"state":"waiting","message":"the index of /r is being closed"})),
        (Waiting { message: "the index of /r is being closed".into() }, Some(QueuePlace::Queued { jobs_ahead: 1, cold_builds_ahead: 0 }),
            "[i] Layer build: waiting: the index of /r is being closed", json!({"state":"waiting","message":"the index of /r is being closed"})),
        (Running, None, "Layer build: building", json!({"state":"running"})),
        (Built, None, "Layer build: built", json!({"state":"built"})),
        (Failed { message: "boom".into() }, None, "[ERR] Layer build: failed: boom", json!({"state":"failed","message":"boom"})),
    ] {
        let mut text = b"Status\n".to_vec();
        render_layer_build(&state, place.as_ref(), false, &ASCII_GLYPHS, &mut text).unwrap();
        assert!(String::from_utf8(text).unwrap().ends_with(&format!("{line}\n")));
        let mut report = br#"{"initialized":true}"#.to_vec();
        render_layer_build(&state, place.as_ref(), true, &ASCII_GLYPHS, &mut report).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&report).unwrap(), json!({"initialized":true,"layerBuild":build}));
    }
}
