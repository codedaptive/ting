// codechi:test zut
use super::{base_chain, layer_base_moved};

#[test]
fn layer_base_moved_compares_the_whole_stack() {
    let integration = base_chain(5, None);
    let moved = base_chain(6, None);
    for (name, recorded, chain, expected) in [
        (
            "request current over zone over integration",
            Some("7/5"),
            base_chain(7, Some(&integration)),
            false,
        ),
        (
            "integration moves to 6, the zone's catch-up changes none of its rows: zone still 7; the request recorded 7/5 and reads stale",
            Some("7/5"),
            base_chain(7, Some(&moved)),
            true,
        ),
        (
            "request caught up, records 7/6",
            Some("7/6"),
            base_chain(7, Some(&moved)),
            false,
        ),
        ("zone's rows changed", Some("7/5"), base_chain(8, Some(&integration)), true),
        ("layer with nothing recorded over a full base", None, base_chain(7, None), false),
        (
            "layer with nothing recorded over a layer",
            None,
            base_chain(7, Some(&integration)),
            true,
        ),
    ] {
        assert_eq!(layer_base_moved(recorded, &chain), expected, "{name}");
    }
}
