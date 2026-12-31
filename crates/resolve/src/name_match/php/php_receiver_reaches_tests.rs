// codechi:test zit
//! Whether a PHP receiver is named after a class that reaches a method (fork `name-matcher.ts:9226-9246`).

use super::php_fixture::{php, project};
use super::php_receiver_reaches::php_receiver_reaches;
use ::shared::NodeKind;

/// Each row: the receiver, the method's qualified name, and whether the receiver's name reaches its owner.
#[test]
fn a_receiver_named_after_a_class_whose_ancestry_holds_the_owner() {
    let ctx = project(
        &[
            ("page.php", "<?php\nnamespace App;\nclass Page extends Entity {\n}\n"),
            ("entity.php", "<?php\nnamespace App;\nclass Entity {\n}\n"),
            ("role.php", "<?php\nnamespace App;\nclass Role extends Model {\n}\n"),
        ],
        vec![
            php(NodeKind::Class, "App::Page", "page.php", 3, 4),
            php(NodeKind::Class, "App::Entity", "entity.php", 3, 4),
            php(NodeKind::Class, "App::Role", "role.php", 3, 4),
        ],
    );
    let rows = [
        ("$page", "App::Entity::save", true),
        ("this.page", "App::Entity::save", true),
        ("$newRole", "App::Role::users", true),
        ("$role", "App::Entity::save", false),
        ("$", "App::Entity::save", false),
        ("$page", "save", false),
    ];
    for (receiver, qn, expected) in rows {
        let method = php(NodeKind::Method, qn, "m.php", 1, 1);
        assert_eq!(php_receiver_reaches(receiver, &method, &ctx), expected, "{receiver} {qn}");
    }
}
