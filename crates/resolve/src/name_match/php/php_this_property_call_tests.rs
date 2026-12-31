// codechi:test rit
//! A PHP call through a property of `$this`. Expected values from fork name-matcher.ts:24428-24446.

use super::php_fixture::{php, project};
use super::php_this_property_call::php_this_property_call;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

const CALLER: &str = "<?php
namespace App;
use App\\Utils\\Validator;
class A {
    public function __construct(private readonly Validator $validator, private Logger $logger, private Plain $plain) {}
    function run() {
        $this->validator->check();
    }
}
";

/// Each row: the reference on line 7 and the decided answer (target, confidence, how), or `None` for a name of
/// another shape.
#[test]
fn zut_php_this_property_call() {
    let ctx = project(
        &[
            ("a.php", CALLER),
            ("validator.php", "<?php\nnamespace App\\Utils;\nclass Validator {\n    function check() {}\n}\n"),
            ("logger.php", "<?php\nnamespace Lib;\nclass Logger {\n    function log() {}\n}\n"),
            ("plain.php", "<?php\nnamespace App;\nclass Plain {\n}\n"),
            ("other.php", "<?php\nnamespace Other;\nclass Plain {\n    function go() {}\n}\n"),
        ],
        vec![
            php(NodeKind::Class, "App::A", "a.php", 4, 9),
            php(NodeKind::Method, "App::A::run", "a.php", 6, 8),
            php(NodeKind::Class, "App\\Utils::Validator", "validator.php", 3, 5),
            php(NodeKind::Method, "App\\Utils::Validator::check", "validator.php", 4, 4),
            php(NodeKind::Class, "Lib::Logger", "logger.php", 3, 5),
            php(NodeKind::Method, "Lib::Logger::log", "logger.php", 4, 4),
            php(NodeKind::Class, "App::Plain", "plain.php", 3, 4),
            php(NodeKind::Method, "Other::Plain::go", "other.php", 4, 4),
        ],
    );
    let typed = Some(Some(("App\\Utils::Validator::check", 0.9, ResolvedBy::InstanceMethod)));
    let by_name = Some(Some(("Lib::Logger::log", 0.9, ResolvedBy::InstanceMethod)));
    let plain_by_name = Some(Some(("Other::Plain::go", 0.9, ResolvedBy::InstanceMethod)));
    let rows = [
        ("the type named in the file has it", "this->validator.check", typed),
        ("an undeclared qualified name, found on the type as written", "this->logger.log", by_name),
        ("a declared type without it, found on the type as written", "this->plain.go", plain_by_name),
        ("the type has no such method anywhere", "this->validator.missing", Some(None)),
        ("no type read decides no edge", "this->thing.run", Some(None)),
        ("a deeper chain is another shape", "this->a->b.check", None),
        ("a plain receiver is another shape", "validator.check", None),
    ];
    for (label, name, expected) in rows {
        let r = uref("App::A::run", name, EdgeKind::Calls.into(), "a.php", Language::Php, 7);
        let got = php_this_property_call(&r, &ctx, &SwiftMemo::default());
        let got = got.as_ref().map(|a| a.as_ref().map(|m| (m.target_node_id.as_str(), m.confidence, m.resolved_by)));
        assert_eq!(got, expected, "{label}");
    }
}
