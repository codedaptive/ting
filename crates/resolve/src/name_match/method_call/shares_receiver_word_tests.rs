// codechi:test rit
use super::shares_receiver_word::shares_receiver_word;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn method(qualified: &str) -> ::shared::Node {
    node(
        "1",
        NodeKind::Method,
        "m",
        qualified,
        "A.swift",
        Language::Swift,
        1,
    )
}

#[test]
fn a_receiver_named_after_the_owner() {
    assert!(shares_receiver_word("cbsecurity", &method("CBSecurity::m")));
    assert!(shares_receiver_word("executor1", &method("Executor::m")));
    assert!(shares_receiver_word(
        "web_push_request",
        &method("WebPushRequest::m")
    ));
    assert!(shares_receiver_word("decodedImage", &method("UIImage::m")));
}

#[test]
fn a_class_prefix_or_another_name_is_not() {
    assert!(!shares_receiver_word("entries", &method("ChartData::m")));
    assert!(!shares_receiver_word("ui", &method("UIView::m")));
    assert!(!shares_receiver_word("x", &method("m")));
}
