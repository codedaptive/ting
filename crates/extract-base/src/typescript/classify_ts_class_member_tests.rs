// codechi:test zit
// Fork 4fdda779 languages/typescript.ts:18-52 (#808): callable fields are methods, other fields properties.
use super::classify_ts_class_member::classify_ts_class_member;
use super::parse_tsjs::{first_of_kind, parse};
use ::shared::NodeKind;

fn classify(grammar: &str, kind: &str, source: &str) -> NodeKind {
    let tree = parse(grammar, source);
    classify_ts_class_member(first_of_kind(tree.root_node(), kind))
}

#[test]
fn ts_fields_by_value() {
    let field = "public_field_definition";
    assert_eq!(classify("typescript", field, "class A { onScroll = throttle(() => {}); }"), NodeKind::Method);
    assert_eq!(classify("typescript", field, "class A { h = () => {}; }"), NodeKind::Method);
    assert_eq!(classify("typescript", field, "class A { public fonts: Fonts; }"), NodeKind::Property);
    assert_eq!(classify("typescript", field, "class A { count = 0; }"), NodeKind::Property);
    assert_eq!(classify("typescript", field, "class A { static defaults = { a: 1 }; }"), NodeKind::Property);
}

#[test]
fn js_fields_by_value() {
    assert_eq!(classify("javascript", "field_definition", "class A { h = function() {}; }"), NodeKind::Method);
    assert_eq!(classify("javascript", "field_definition", "class A { count = 0; }"), NodeKind::Property);
}

#[test]
fn methods_stay_methods() {
    assert_eq!(classify("typescript", "method_definition", "class A { get x() { return 1; } }"), NodeKind::Method);
    assert_eq!(classify("typescript", "method_signature", "interface I { m(): void; }"), NodeKind::Method);
}
