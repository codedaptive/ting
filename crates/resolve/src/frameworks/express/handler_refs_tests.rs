// codechi:test rit
use super::express_route_node::express_route_node;
use super::handler_refs::handler_refs;
use ::shared::{EdgeKind, Language, ReferenceKind};

// Fork express.ts:561-566: a wrapper's `function` callback followed by more arguments is not the handler, so its
// body's calls are not the route's, and the wrapper call names no handler either.
#[test]
fn zut_wrapper_callback_followed_by_more_arguments_is_not_the_handler() {
    let route = express_route_node("app.js", 1, "get", "/a", 0, Language::Javascript, 0);
    let args = " withErrors(function onErr(e) { ignored(); }, ctrl.list)";
    assert!(handler_refs(args, args, 0, args, &route).is_empty());
}

// Fork express.ts:572: a named handler whose whole text has no tail identifier is read after its last comma. The
// call's scan balances only parentheses, so an unclosed `{` keeps its comma inside one argument.
#[test]
fn zut_named_handler_falls_back_to_the_text_after_its_last_comma() {
    let route = express_route_node("app.js", 3, "get", "/a", 0, Language::Javascript, 0);
    let args = " { opts.x, handler";
    let refs = handler_refs(args, args, 0, args, &route);
    assert_eq!(refs.iter().map(|r| (r.reference_name.as_str(), r.reference_kind, r.line, r.column)).collect::<Vec<_>>(), [
        ("handler", ReferenceKind::Edge(EdgeKind::References), 3, 0),
    ]);
}
