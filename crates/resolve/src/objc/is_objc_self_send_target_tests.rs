// codechi:test rit
use super::is_objc_self_send_target::is_objc_self_send_target;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn objc(kind: NodeKind, qualified: &str, file: &str) -> Node {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    node(qualified, kind, name, qualified, file, Language::Objc, 1)
}

fn hierarchy() -> Vec<String> {
    vec!["Child".into(), "Base".into(), "NSObject".into()]
}

#[test]
fn a_member_of_the_hierarchy_and_super_goes_past_the_senders_class() {
    let h = hierarchy();
    let own = objc(NodeKind::Method, "Child::init", "Child.m");
    let base = objc(NodeKind::Method, "Base::init", "Base.m");
    let other = objc(NodeKind::Method, "Other::init", "Other.m");
    assert!(is_objc_self_send_target(&own, Some(&h), "Child.m", false));
    assert!(!is_objc_self_send_target(&own, Some(&h), "Child.m", true));
    assert!(is_objc_self_send_target(&base, Some(&h), "Child.m", true));
    assert!(!is_objc_self_send_target(
        &other,
        Some(&h),
        "Child.m",
        false
    ));
    // Outside any class, or a member with no owner, anything goes.
    assert!(is_objc_self_send_target(&other, None, "Child.m", false));
    assert!(is_objc_self_send_target(
        &objc(NodeKind::Property, "loose", "X.h"),
        Some(&h),
        "Child.m",
        false
    ));
}

#[test]
fn a_function_from_a_lost_implementation_counts_in_its_own_file_or_a_hierarchy_file() {
    let h = hierarchy();
    let here = objc(NodeKind::Function, "init", "Child.m");
    let base = objc(NodeKind::Function, "init", "src/Base.m");
    let far = objc(NodeKind::Function, "init", "src/Far.m");
    assert!(is_objc_self_send_target(&here, Some(&h), "Child.m", false));
    assert!(!is_objc_self_send_target(&here, Some(&h), "Child.m", true));
    assert!(is_objc_self_send_target(&base, Some(&h), "Child.m", true));
    assert!(!is_objc_self_send_target(&far, Some(&h), "Child.m", false));
    assert!(is_objc_self_send_target(&far, None, "Child.m", true));
}
