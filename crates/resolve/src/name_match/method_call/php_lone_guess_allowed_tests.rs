// codechi:test rit
//! The PHP untyped-receiver gate on the one method of a name. Expected values from fork name-matcher.ts:25432-25435,
//! :31764 and `phpReceiverReaches`, :9226-9246.

use super::php_lone_guess_allowed::php_lone_guess_allowed;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn php(kind: NodeKind, qn: &str, file: &str, start: u32, end: u32) -> Node {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    let mut n = node(qn, kind, name, qn, file, Language::Php, start);
    n.end_line = end;
    n
}

/// BookStack's `Entity::save`, `Page`, which extends `Entity`, and `Role`, an Eloquent model outside the repository.
#[test]
fn zut_php_lone_guess_allowed() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("app/Entity.php", "<?php\nnamespace App;\nclass Entity {\n    function save() {}\n}\n");
    ctx.add_file("app/Page.php", "<?php\nnamespace App;\nclass Page extends Entity {\n}\n");
    ctx.add_file("app/Role.php", "<?php\nnamespace App;\nuse Illuminate\\Database\\Eloquent\\Model;\nclass Role extends Model {\n}\n");
    let save = php(NodeKind::Method, "App::Entity::save", "app/Entity.php", 4, 4);
    for n in [
        php(NodeKind::Class, "App::Entity", "app/Entity.php", 3, 5),
        save.clone(),
        php(NodeKind::Class, "App::Page", "app/Page.php", 3, 4),
        php(NodeKind::Class, "App::Role", "app/Role.php", 4, 5),
    ] {
        ctx.add_node(n);
    }
    for (receiver, allowed) in [
        ("this", true),
        ("SELF", true),
        ("super", true),
        // The fork's sender pattern has no `$`.
        ("$this", false),
        ("entityStore", true),
        ("$page", true),
        ("$homePage", true),
        ("$role", false),
        ("$request", false),
    ] {
        assert_eq!(php_lone_guess_allowed(receiver, &save, &ctx), allowed, "{receiver}");
    }
}
