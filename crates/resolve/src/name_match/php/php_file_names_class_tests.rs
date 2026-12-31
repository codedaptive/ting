// codechi:test zit
//! Whether a PHP file names a class by its short name (fork `name-matcher.ts:9370-9382`).

use super::php_file_names_class::php_file_names_class;
use super::php_fixture::{php, project};
use ::shared::NodeKind;

/// Each row: the candidate class's qualified name, the calling file's text, and whether the file names it.
#[test]
fn own_namespace_or_an_import_compared_lowercased() {
    let rows = [
        ("App\\Models::User", "<?php\nnamespace App\\Models;\nclass A {}\n", true),
        ("App\\Models::User", "<?php\nnamespace App\\Http;\nuse App\\Models\\User as U;\nclass A {}\n", true),
        ("App\\Models::User", "<?php\nnamespace App\\Http;\nuse app\\models\\user;\nclass A {}\n", true),
        ("App\\Models::User", "<?php\nnamespace App\\Http;\nuse App\\Models\\{Post, User};\nclass A {}\n", true),
        // Drupal's `$entity` is no views plugin `Entity` in a namespace the file never mentions.
        ("App\\Models::User", "<?php\nnamespace App\\Http;\nclass A {}\n", false),
        ("User", "<?php\nclass A {}\n", true),
        ("User", "<?php\nnamespace App;\nclass A {}\n", false),
    ];
    for (qn, text, expected) in rows {
        let ctx = project(&[("f.php", text)], vec![]);
        let candidate = php(NodeKind::Class, qn, "user.php", 1, 2);
        assert_eq!(php_file_names_class(&candidate, "f.php", &ctx), expected, "{qn}: {text}");
    }
}
