// codechi:test rit
use super::read_swift_call::read_swift_call;
use super::swift_call_kind::SwiftCallKind;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

const SRC: &str = "x
    highlightValue(1)
    super.reset()
    self.cancel()
    axis.entries.removeAll()
    return data.kf.contains(jpeg: 0xC2)
    let a = URLQueryDecoder().decode(Int.self)
    let v = table[2]
    self.items.sort()
";

fn read(name: &str, line: u32, column: u32) -> Option<super::swift_call::SwiftCall> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.swift", SRC);
    let mut r = uref(
        "f",
        name,
        EdgeKind::Calls.into(),
        "A.swift",
        Language::Swift,
        line,
    );
    r.column = column;
    read_swift_call(&r, &ctx)
}

#[test]
fn bare_self_and_super() {
    assert_eq!(
        read("highlightValue", 2, 4).unwrap().kind,
        SwiftCallKind::Bare
    );
    assert_eq!(read("reset", 3, 0).unwrap().kind, SwiftCallKind::OnSuper);
    assert_eq!(read("cancel", 4, 0).unwrap().kind, SwiftCallKind::OnSelf);
}

#[test]
fn a_chain_keeps_its_receiver_label_and_construction() {
    let chain = read("removeAll", 5, 0).unwrap();
    assert_eq!(
        (chain.kind, chain.receiver.as_str()),
        (SwiftCallKind::Chained, "axis.entries")
    );
    let labelled = read("contains", 6, 0).unwrap();
    assert_eq!(
        (labelled.receiver.as_str(), labelled.label.as_str()),
        ("data.kf", "jpeg")
    );
    let made = read("decode", 7, 0).unwrap();
    assert_eq!(made.constructed.as_deref(), Some("URLQueryDecoder"));
    // `self.items.sort()` is a chain on `self.items`, not a call through self.
    assert_eq!(read("sort", 9, 0).unwrap().kind, SwiftCallKind::Chained);
}

#[test]
fn a_subscript_and_a_missing_name() {
    assert!(read("table", 8, 0).unwrap().subscript);
    assert_eq!(read("nothing", 2, 0), None);
    assert_eq!(read("x", 99, 0), None);
}
