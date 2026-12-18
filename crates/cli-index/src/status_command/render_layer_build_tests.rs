// codechi:test zut
use super::render_layer_build::render_layer_build;
use cli_support::ASCII_GLYPHS;
use serde_json::{Value, json};
use server_core::protocol::LayerState::*;

#[test]
fn layer_build_text_and_json() {
    for (state, line, build) in [
        (Queued, "Layer build: queued", json!({"state":"queued"})),
        (Running, "Layer build: building", json!({"state":"running"})),
        (Built, "Layer build: built", json!({"state":"built"})),
        (Failed { message: "boom".into() }, "[ERR] Layer build: failed: boom", json!({"state":"failed","message":"boom"})),
    ] {
        let mut text = b"Status\n".to_vec();
        render_layer_build(&state, false, &ASCII_GLYPHS, &mut text).unwrap();
        assert!(String::from_utf8(text).unwrap().ends_with(&format!("{line}\n")));
        let mut report = br#"{"initialized":true}"#.to_vec();
        render_layer_build(&state, true, &ASCII_GLYPHS, &mut report).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&report).unwrap(), json!({"initialized":true,"layerBuild":build}));
    }
}
