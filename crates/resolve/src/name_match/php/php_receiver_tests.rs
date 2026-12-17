// codechi:test rit
//! The PHP receiver step's routing. Expected values from fork name-matcher.ts:24374-25546.

use crate::name_match::ExactNameMemo;
use super::php_fixture::{php, project};
use super::php_receiver::php_receiver;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

const CALLER: &str = "<?php
namespace App;
class C {
    function typed(Entry $entry) {
        $entry->getName();
    }
    function loose($entry) {
        $entry->getName();
    }
}
";

/// Each row: the reference, its line and the answer (target, confidence, how).
#[test]
fn zut_php_receiver() {
    let ctx = project(
        &[("c.php", CALLER), ("entry.php", "<?php\nnamespace App;\nclass Entry {\n    function getName() {}\n}\n")],
        vec![
            php(NodeKind::Class, "App::C", "c.php", 3, 10),
            php(NodeKind::Method, "App::C::typed", "c.php", 4, 6),
            php(NodeKind::Method, "App::C::loose", "c.php", 7, 9),
            php(NodeKind::Class, "App::Entry", "entry.php", 3, 5),
            php(NodeKind::Method, "App::Entry::getName", "entry.php", 4, 4),
        ],
    );
    let target = "App::Entry::getName";
    let rows = [
        ("a typed receiver", "entry.getName", 5, Some((target, 0.9, ResolvedBy::InstanceMethod))),
        ("an untyped receiver goes to the guesses", "entry.getName", 8, Some((target, 0.8, ResolvedBy::InstanceMethod))),
        ("a class call goes to the guesses", "Entry::getName", 8, Some((target, 0.85, ResolvedBy::QualifiedName))),
        ("an untyped property decides alone", "this->entry.getName", 8, None),
        ("a deeper property chain takes no step", "this->a->entry.getName", 8, None),
    ];
    for (label, name, line, expected) in rows {
        let r = uref("App::C::typed", name, EdgeKind::Calls.into(), "c.php", Language::Php, line);
        let got = php_receiver(&r, &ctx, &ExactNameMemo::default(), &SwiftMemo::default(), &JsImportResolver::new());
        let got = got.as_ref().map(|m| (m.target_node_id.as_str(), m.confidence, m.resolved_by));
        assert_eq!(got, expected, "{label}");
    }
}
