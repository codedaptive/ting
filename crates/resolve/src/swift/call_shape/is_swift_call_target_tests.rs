// codechi:test rit
use super::is_swift_call_target::is_swift_call_target;
use super::swift_call::SwiftCall;
use super::swift_call_kind::SwiftCallKind;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn call(kind: SwiftCallKind, receiver: &str) -> SwiftCall {
    SwiftCall {
        kind,
        receiver: receiver.into(),
        label: String::new(),
        subscript: false,
        constructed: None,
    }
}

fn at(kind: NodeKind, name: &str, qualified: &str, file: &str) -> Node {
    node(qualified, kind, name, qualified, file, Language::Swift, 1)
}

fn hierarchy() -> Vec<(String, usize)> {
    vec![("Leaf".to_string(), 0), ("Base".to_string(), 1)]
}

#[test]
fn a_bare_self_or_super_call_stays_in_the_hierarchy() {
    let ctx = MemoryContext::default();
    let r = uref(
        "f",
        "reset",
        EdgeKind::Calls.into(),
        "Sources/A.swift",
        Language::Swift,
        1,
    );
    let own = at(NodeKind::Method, "reset", "Leaf::reset", "Sources/A.swift");
    let base = at(NodeKind::Method, "reset", "Base::reset", "Sources/B.swift");
    let other = at(NodeKind::Method, "reset", "Other::reset", "Sources/C.swift");
    let h = hierarchy();
    let bare = call(SwiftCallKind::Bare, "");
    assert!(is_swift_call_target(&own, &bare, &h, &r, &ctx));
    assert!(!is_swift_call_target(&other, &bare, &h, &r, &ctx));
    let sup = call(SwiftCallKind::OnSuper, "");
    assert!(!is_swift_call_target(&own, &sup, &h, &r, &ctx));
    assert!(is_swift_call_target(&base, &sup, &h, &r, &ctx));
}

#[test]
fn a_global_value_elsewhere_and_a_test_targets_member_are_out() {
    let ctx = MemoryContext::default();
    let r = uref(
        "f",
        "min",
        EdgeKind::Calls.into(),
        "Sources/A.swift",
        Language::Swift,
        1,
    );
    let bare = call(SwiftCallKind::Bare, "");
    let global = at(
        NodeKind::Constant,
        "min",
        "min",
        "Demo/Chart.playground/Contents.swift",
    );
    assert!(!is_swift_call_target(&global, &bare, &[], &r, &ctx));
    let helper = at(NodeKind::Function, "help", "help", "Tests/AppTests/H.swift");
    assert!(!is_swift_call_target(&helper, &bare, &[], &r, &ctx));
    let free = at(NodeKind::Function, "help", "help", "Sources/H.swift");
    assert!(is_swift_call_target(&free, &bare, &[], &r, &ctx));
    assert!(!is_swift_call_target(
        &free,
        &call(SwiftCallKind::Chained, "x"),
        &[],
        &r,
        &ctx
    ));
}

#[test]
fn a_chained_std_named_call_needs_the_owner_named_or_labelled() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "Sources/D.swift",
        "class ChartData {\n    func removeAll() {}\n}\n",
    );
    ctx.add_node({
        let mut d = at(NodeKind::Class, "ChartData", "ChartData", "Sources/D.swift");
        d.end_line = 3;
        d
    });
    let r = uref(
        "f",
        "removeAll",
        EdgeKind::Calls.into(),
        "Sources/A.swift",
        Language::Swift,
        1,
    );
    let mut member = at(
        NodeKind::Method,
        "removeAll",
        "ChartData::removeAll",
        "Sources/D.swift",
    );
    member.start_line = 2;
    assert!(!is_swift_call_target(
        &member,
        &call(SwiftCallKind::Chained, "axis.entries"),
        &[],
        &r,
        &ctx
    ));
    assert!(is_swift_call_target(
        &member,
        &call(SwiftCallKind::Chained, "chartData"),
        &[],
        &r,
        &ctx
    ));
    let mut made = call(SwiftCallKind::Chained, "");
    made.constructed = Some("ChartData".into());
    assert!(is_swift_call_target(&member, &made, &[], &r, &ctx));
    made.constructed = Some("JSONDecoder".into());
    assert!(!is_swift_call_target(&member, &made, &[], &r, &ctx));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_chained_call_on_a_typed_property_is_that_types_or_what_it_inherits() {
    use crate::test_support::node_at;
    use crate::test_support::swift_project;
    let ctx = swift_project(&[
        ("Sources/Cache/ImageCache.swift", "open class ImageCache {\n    open func imageCachedType() -> Int { 0 }\n}\n"),
        ("Tests/Kit/Prefetch.swift", "class Evicting: ImageCache {\n    override func imageCachedType() -> Int { 1 }\n}\n"),
        ("Tests/Kit/CacheTests.swift", "class CacheTests {\n    var cache: ImageCache!\n    func run() {\n        _ = self.cache.imageCachedType()\n    }\n}\n"),
    ]);
    let r = uref(
        "f",
        "imageCachedType",
        EdgeKind::Calls.into(),
        "Tests/Kit/CacheTests.swift",
        Language::Swift,
        4,
    );
    let own = node_at(&ctx, "Sources/Cache/ImageCache.swift", 2);
    let sub = node_at(&ctx, "Tests/Kit/Prefetch.swift", 2);
    for receiver in ["self.cache", "cache"] {
        let c = call(SwiftCallKind::Chained, receiver);
        assert!(is_swift_call_target(&own, &c, &[], &r, &ctx), "{receiver}");
        assert!(!is_swift_call_target(&sub, &c, &[], &r, &ctx), "{receiver}");
    }
    let untyped = call(SwiftCallKind::Chained, "other");
    assert!(is_swift_call_target(&sub, &untyped, &[], &r, &ctx));
}
