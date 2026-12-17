// codechi:test zut
use super::chain_routes::chain_routes;
use ::shared::Language;

// Fork express.ts:243: the next link, up to its `(`, must lie in the 64 UTF-16 units after the previous call.
#[test]
fn zut_a_link_must_lie_within_64_utf16_units() {
    let near = format!("router.route('/x'){}.get(a)", " ".repeat(59));
    assert_eq!(chain_routes("a.js", &near, &near, Language::Javascript, 0).nodes.len(), 1);
    let far = format!("router.route('/x'){}.get(a)", " ".repeat(60));
    assert!(chain_routes("a.js", &far, &far, Language::Javascript, 0).nodes.is_empty());
}
