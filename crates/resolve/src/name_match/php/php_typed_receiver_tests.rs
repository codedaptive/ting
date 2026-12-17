// codechi:test rit
//! The typed step of a dotted PHP call. Expected values from fork name-matcher.ts:24577-24896.

use super::php_fixture::{php, project};
use super::php_typed_receiver::php_typed_receiver;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

const CALLER: &str = "<?php
namespace App;
use App\\Repo\\PostRepository;
class C {
    function run(PostRepository $posts, Plain $plain, Magic $magic, Kid $kid, Gone $gone, \\Ext\\Thing $thing, $loose) {
        $made = new \\Ext\\Made();
        $post = Post::find(1);
        $post->save();
    }
}
";

/// Each row: the receiver and method called on line 8, the decided answer (target, confidence, how) and whether the
/// receiver's type is declared.
#[test]
fn zut_php_typed_receiver() {
    let ns = "<?php\nnamespace App;\n";
    let ctx = project(
        &[
            ("c.php", CALLER),
            ("repo.php", "<?php\nnamespace App\\Repo;\nclass PostRepository {\n    function findLatest() {}\n}\n"),
            ("plain.php", &format!("{ns}class Plain {{\n}}\n")),
            ("magic.php", &format!("{ns}class Magic {{\n    function __call($n, $a) {{}}\n}}\n")),
            ("kid.php", &format!("{ns}class Kid extends \\Vendor\\Base {{\n}}\n")),
            ("post.php", &format!("{ns}class Post extends \\Illuminate\\Database\\Eloquent\\Model {{\n    function save() {{}}\n}}\n")),
            ("other.php", "<?php\nnamespace Other;\nclass Plain {\n    function go() {}\n}\n"),
        ],
        vec![
            php(NodeKind::Class, "App::C", "c.php", 4, 10),
            php(NodeKind::Method, "App::C::run", "c.php", 5, 9),
            php(NodeKind::Class, "App\\Repo::PostRepository", "repo.php", 3, 5),
            php(NodeKind::Method, "App\\Repo::PostRepository::findLatest", "repo.php", 4, 4),
            php(NodeKind::Class, "App::Plain", "plain.php", 3, 4),
            php(NodeKind::Class, "App::Magic", "magic.php", 3, 5),
            php(NodeKind::Method, "App::Magic::__call", "magic.php", 4, 4),
            php(NodeKind::Class, "App::Kid", "kid.php", 3, 4),
            php(NodeKind::Class, "App::Post", "post.php", 3, 5),
            php(NodeKind::Method, "App::Post::save", "post.php", 4, 4),
            php(NodeKind::Class, "Other::Plain", "other.php", 3, 5),
            php(NodeKind::Method, "Other::Plain::go", "other.php", 4, 4),
            php(NodeKind::Method, "Other::Magic::go", "other.php", 6, 6),
            php(NodeKind::Method, "Other::Kid::go", "other.php", 7, 7),
        ],
    );
    let edge = |target| Some(Some((target, 0.9, ResolvedBy::InstanceMethod)));
    let rows = [
        ("a typed parameter's type has it", "posts", "findLatest", edge("App\\Repo::PostRepository::findLatest"), true),
        ("a whole declared type lacking it stays open", "plain", "go", None, true),
        ("a type with __call takes a namesake", "magic", "go", edge("Other::Magic::go"), true),
        ("a type leaving the repository takes a namesake", "kid", "go", edge("Other::Kid::go"), true),
        ("an undeclared type name decides no edge", "gone", "go", Some(None), false),
        ("a parameter's namespaced type is read as its whole qualified name", "thing", "go", Some(None), false),
        ("a constructed type keeps its leading backslash", "made", "go", None, false),
        ("an untyped parameter decides nothing", "loose", "go", None, false),
        ("an Eloquent factory's model", "post", "save", edge("App::Post::save"), true),
    ];
    for (label, receiver, method, answer, declared) in rows {
        let r = uref("App::C::run", &format!("{receiver}.{method}"), EdgeKind::Calls.into(), "c.php", Language::Php, 8);
        let (got, got_declared) = php_typed_receiver(receiver, method, &r, &ctx, &SwiftMemo::default());
        let got = got.as_ref().map(|a| a.as_ref().map(|m| (m.target_node_id.as_str(), m.confidence, m.resolved_by)));
        assert_eq!((got, got_declared), (answer, declared), "{label}");
    }
}
