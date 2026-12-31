// codechi:test zut
use super::swift_labels_fit::swift_labels_fit;

fn labels(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn labels_fit_in_order() {
    assert!(swift_labels_fit(&labels(&["on"]), "on db: Int"));
    assert!(swift_labels_fit(
        &labels(&["on", "limit"]),
        "on db: Int, limit: Int"
    ));
    assert!(!swift_labels_fit(
        &labels(&["on"]),
        "on db: Int, limit: Int"
    ));
    assert!(!swift_labels_fit(&labels(&["at"]), "on db: Int"));
}

#[test]
fn a_default_or_variadic_parameter_may_be_left_out() {
    assert!(swift_labels_fit(
        &labels(&["on"]),
        "on db: Int, limit: Int = 3"
    ));
    assert!(swift_labels_fit(&labels(&[]), "_ items: Int..."));
}

#[test]
fn an_underscore_label_attributes_and_inout() {
    assert!(swift_labels_fit(&labels(&["_"]), "_ x: Int"));
    assert!(swift_labels_fit(&labels(&["x"]), "@escaping x: () -> Void"));
    assert!(swift_labels_fit(&labels(&["v"]), "inout v: Int"));
    assert!(swift_labels_fit(&labels(&[]), ""));
}
