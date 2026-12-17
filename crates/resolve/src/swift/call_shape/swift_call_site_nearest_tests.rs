// codechi:test rit
use super::swift_call::SwiftCall;
use super::swift_call_kind::SwiftCallKind;
use super::swift_call_site::SwiftCallSite;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn method(id: &str, qualified: &str) -> Node {
    node(
        id,
        NodeKind::Method,
        "cancel",
        qualified,
        "A.swift",
        Language::Swift,
        1,
    )
}

fn r() -> UnresolvedRef {
    uref(
        "f",
        "cancel",
        EdgeKind::Calls.into(),
        "A.swift",
        Language::Swift,
        1,
    )
}

fn kept(kind: SwiftCallKind, r: &UnresolvedRef) -> Vec<String> {
    let site = SwiftCallSite {
        r,
        call: Some(SwiftCall {
            kind,
            receiver: "x".into(),
            label: String::new(),
            subscript: false,
            constructed: None,
        }),
        hierarchy: vec![("Download".to_string(), 0), ("Request".to_string(), 1)],
    };
    let candidates = vec![
        method("1", "Download::cancel"),
        method("2", "Request::cancel"),
    ];
    site.nearest(candidates).into_iter().map(|n| n.id).collect()
}

#[test]
fn a_bare_call_keeps_the_nearest_member_and_a_chained_call_keeps_all() {
    let r = r();
    assert_eq!(kept(SwiftCallKind::Bare, &r), ["1"]);
    assert_eq!(kept(SwiftCallKind::OnSelf, &r), ["1"]);
    assert_eq!(kept(SwiftCallKind::Chained, &r), ["1", "2"]);
}
