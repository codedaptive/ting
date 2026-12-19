use super::render_index_sync::render_index_sync;
use super::render_layer_build::render_layer_build;
use super::status_part::StatusPart;
use ::cli_support::Glyphs;
use ::server_core::protocol::CliCommandCall;

pub(super) fn write_build_line(call: &CliCommandCall<'_>, json: bool, g: &Glyphs, out: &mut Vec<u8>) -> Result<(), String> {
    let place = call.queue_place.as_ref();
    match (&call.layer_state, place) {
        (Some(state), _) if !call.not_read_in_time.contains(&StatusPart::LayerBuild.json_keys()[0]) => render_layer_build(state, place, json, g, out),
        (None, Some(place)) if !call.not_read_in_time.contains(&StatusPart::IndexSync.json_keys()[0]) => render_index_sync(place, json, g, out),
        _ => Ok(()),
    }.map_err(|e| e.to_string())
}
