// codechi:test rit
//! The receiver-name guesses for a PHP call. Expected values from fork name-matcher.ts:25106-25546.

use crate::name_match::ExactNameMemo;
use super::php_fixture::{php, project};
use super::php_receiver_guesses::php_receiver_guesses;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

/// Each row: the receiver of `getName` on line 5, whether the typed step found its type declared, and the guess
/// (target, confidence, how).
#[test]
fn zut_php_receiver_guesses() {
    let ctx = project(
        &[
            ("c.php", "<?php\nnamespace App;\nclass C {\n    function go($entry) {\n        $entry->getName();\n    }\n}\n"),
            ("entry.php", "<?php\nnamespace App;\nclass Entry {\n    function getName() {}\n}\n"),
        ],
        vec![
            php(NodeKind::Class, "App::C", "c.php", 3, 7),
            php(NodeKind::Method, "App::C::go", "c.php", 4, 6),
            php(NodeKind::Class, "App::Entry", "entry.php", 3, 5),
            php(NodeKind::Method, "App::Entry::getName", "entry.php", 4, 4),
        ],
    );
    let target = "App::Entry::getName";
    let rows = [
        ("strategy 1: the receiver names the class", "Entry", false, Some((target, 0.85, ResolvedBy::QualifiedName))),
        ("an outside type's name stops the guesses", "Gone", false, None),
        ("strategy 2: named after the class", "entry", false, Some((target, 0.8, ResolvedBy::InstanceMethod))),
        ("declared: strategy 2 skipped, strategy 3's lone method", "entry", true, Some((target, 0.7, ResolvedBy::InstanceMethod))),
    ];
    for (label, receiver, declared, expected) in rows {
        let r = uref("App::C::go", &format!("{receiver}.getName"), EdgeKind::Calls.into(), "c.php", Language::Php, 5);
        let got = php_receiver_guesses(receiver, "getName", declared, &r, &ctx, &ExactNameMemo::default(), &JsImportResolver::new());
        let got = got.as_ref().map(|m| (m.target_node_id.as_str(), m.confidence, m.resolved_by));
        assert_eq!(got, expected, "{label}");
    }
}
