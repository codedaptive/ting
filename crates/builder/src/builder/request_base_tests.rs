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
        assert!(!request_base(&mut requests, layer.clone(), &base, false, true), "{root}");
        assert_eq!(request_base(&mut requests, layer.clone(), &base, underway, underway), expected, "{root}");
        assert!(!request_base(&mut requests, layer.clone(), &base, false, false), "{root}");
        requests.remove(&layer);
        assert!(request_base(&mut requests, layer, &base, false, false), "{root}");
    }
}
