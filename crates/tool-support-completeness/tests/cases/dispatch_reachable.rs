use ::shared_model::{Language, NodeKind, Visibility};

use tool_support_completeness::*;

#[test]
fn dispatch_reaches_methods_by_rule_46() {
    use Visibility::{Private, Public};
    let rows: [(&str, NodeKind, Language, Option<Visibility>, Option<bool>, Vec<NodeKind>, bool); 13] = [
        ("function in Python", NodeKind::Function, Language::Python, None, None, vec![], false),
        (
            "Rust pub inherent method",
            NodeKind::Method,
            Language::Rust,
            Some(Public),
            None,
            vec![NodeKind::Struct],
            false,
        ),
        ("Rust private method", NodeKind::Method, Language::Rust, Some(Private), None, vec![], true),
        (
            "Rust pub method in a trait",
            NodeKind::Method,
            Language::Rust,
            Some(Public),
            None,
            vec![NodeKind::Trait],
            true,
        ),
        ("Go method", NodeKind::Method, Language::Go, Some(Public), Some(false), vec![], true),
        ("Java public method", NodeKind::Method, Language::Java, Some(Public), Some(false), vec![], true),
        ("Java static method", NodeKind::Method, Language::Java, Some(Public), Some(true), vec![], false),
        ("Java private method", NodeKind::Method, Language::Java, Some(Private), Some(false), vec![], false),
        (
            "Java private interface method",
            NodeKind::Method,
            Language::Java,
            Some(Private),
            Some(false),
            vec![NodeKind::Interface],
            true,
        ),
        (
            "Swift static protocol method",
            NodeKind::Method,
            Language::Swift,
            None,
            Some(true),
            vec![NodeKind::Protocol],
            true,
        ),
        ("Kotlin method, nothing known", NodeKind::Method, Language::Kotlin, None, None, vec![], true),
        ("Python method", NodeKind::Method, Language::Python, Some(Private), Some(true), vec![], true),
        ("Class", NodeKind::Class, Language::Java, None, None, vec![NodeKind::Interface], false),
    ];
    for (name, kind, language, visibility, is_static, owners, expected) in rows {
        assert_eq!(dispatch_reachable(kind, language, visibility, is_static, || owners), expected, "{name}");
    }
}

#[test]
fn owner_kinds_is_not_read_when_a_cheap_rule_already_says_true() {
    let owners = || -> Vec<NodeKind> { panic!("owner_kinds read") };
    assert!(dispatch_reachable(NodeKind::Method, Language::Java, Some(Visibility::Public), Some(false), owners));
}
