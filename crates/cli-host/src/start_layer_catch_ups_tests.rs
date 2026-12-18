// codechi:test zut
use super::start_layer_catch_ups::start_layer_catch_ups;
use std::path::{Path, PathBuf};

#[test]
fn start_layer_catch_ups_asks_every_stale_overlay_bottom_first() {
    let stack = ["/mid", "/bottom"].map(PathBuf::from);
    for (name, bases, stale, want) in [
        ("plain index", &[][..], vec!["/top"], vec![]),
        ("current layers", &stack[..], vec![], vec![]),
        ("stale top only", &stack, vec!["/top"], vec!["/top"]),
        ("stale middle and top", &stack, vec!["/mid", "/top"], vec!["/mid", "/top"]),
        ("bottom is not an overlay", &stack, vec!["/bottom"], vec![]),
    ] {
        let mut asked = Vec::new();
        start_layer_catch_ups(
            Path::new("/top"),
            bases,
            |layer| stale.iter().any(|s| Path::new(s) == layer),
            |layer| asked.push(layer.to_path_buf()),
        );
        assert_eq!(asked, want.into_iter().map(PathBuf::from).collect::<Vec<_>>(), "{name}");
    }
}
