// codechi:test zit
//! The qualified name a PHP class name refers to (fork `name-matcher.ts:9302-9314`).

use super::php_fixture::project;
use super::php_type_qn::php_type_qn;

#[test]
fn a_name_resolves_through_backslash_imports_and_namespace() {
    let ctx = project(
        &[
            ("ns.php", "<?php\nnamespace App\\Http;\nuse App\\Models\\User;\nuse Lib\\Support as Sup;\nclass C {}\n"),
            ("bare.php", "<?php\nclass D {}\n"),
        ],
        vec![],
    );
    let rows = [
        ("\\Foo\\Bar", "ns.php", "Foo::Bar"),
        ("User", "ns.php", "App\\Models::User"),
        ("Sup\\Str", "ns.php", "Lib\\Support::Str"),
        ("Thing", "ns.php", "App\\Http::Thing"),
        ("Sub\\Thing", "ns.php", "App\\Http\\Sub::Thing"),
        ("Thing", "bare.php", "Thing"),
        ("\\Top", "bare.php", "Top"),
        ("A\\B", "bare.php", "A::B"),
    ];
    for (name, file, expected) in rows {
        assert_eq!(php_type_qn(name, file, &ctx), expected, "{name} in {file}");
    }
}
