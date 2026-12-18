// codechi:test zut
use std::collections::HashMap;

use super::hold_key::HoldKey;
use super::request_base::request_base;

#[test]
fn a_layer_requests_one_attempt_even_when_it_found_the_base_running() {
    let mut requests = HashMap::new();
    let base = HoldKey { root: "/base".into(), folder: None };
    for (root, underway, expected) in [("/a", false, true), ("/b", true, false)] {
        let layer = HoldKey { root: root.into(), folder: None };
        assert!(!request_base(&mut requests, layer.clone(), &base, false, true, false), "{root}");
        assert_eq!(request_base(&mut requests, layer.clone(), &base, underway, underway, false), expected, "{root}");
        assert!(!request_base(&mut requests, layer.clone(), &base, false, false, false), "{root}");
        requests.remove(&layer);
        assert!(request_base(&mut requests, layer, &base, false, false, false), "{root}");
    }
}

#[test]
fn a_write_under_way_on_the_base_is_waited_out_unrecorded_so_a_mark_it_leaves_gets_one_attempt() {
    let base = HoldKey { root: "/base".into(), folder: None };
    let layer = HoldKey { root: "/layer".into(), folder: None };
    let mut requests = HashMap::new();
    assert!(!request_base(&mut requests, layer.clone(), &base, true, false, true));
    assert!(!requests.contains_key(&layer), "a write under way records no request");
    assert!(request_base(&mut requests, layer.clone(), &base, false, false, true), "the mark left gets one attempt");
    assert!(!request_base(&mut requests, layer, &base, false, false, true), "and only one");
}
