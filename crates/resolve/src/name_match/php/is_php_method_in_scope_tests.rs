// codechi:test rit
//! Whether a `$this`/`self`/`parent` PHP call can mean a method (fork `name-matcher.ts:9192-9224`).

use super::is_php_method_in_scope::is_php_method_in_scope;
use super::php_fixture::{php, project};
use super::php_self_via::PhpSelfVia::{self, Parent, SelfOwn};
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language, NodeKind};

const PAGE: &str = "<?php\nnamespace App;\nclass Page extends Entity {\n    function a() {\n        $this->save();\n    }\n}\n";
const ENTITY: &str = "<?php\nnamespace App;\nclass Entity {\n    function b() { $this->chapter(); }\n}\n";
const TEST: &str = "<?php\nnamespace App;\nclass MyTest extends \\PHPUnit\\TestCase {\n    function t() { $this->help(); }\n}\n";
const HELPS: &str = "<?php\nnamespace App;\ntrait Helps {\n    function h() { $this->x(); }\n}\n";

/// Each row: the method's qualified name, the calling file and line, how the call was written, and whether the method
/// is in its scope.
#[test]
fn own_ancestry_descendants_and_traits_past_an_outside_parent() {
    let ctx = project(
        &[("page.php", PAGE), ("entity.php", ENTITY), ("test.php", TEST), ("helps.php", HELPS)],
        vec![
            php(NodeKind::Class, "App::Page", "page.php", 3, 7),
            php(NodeKind::Class, "App::Entity", "entity.php", 3, 5),
            php(NodeKind::Class, "App::MyTest", "test.php", 3, 5),
            php(NodeKind::Trait, "App::Helps", "helps.php", 3, 5),
            php(NodeKind::Class, "App::Comparator", "cmp.php", 1, 9),
        ],
    );
    let rows: [(&str, &str, u32, PhpSelfVia, bool); 13] = [
        ("free", "page.php", 5, SelfOwn, true),
        ("App::Entity::save", "page.php", 5, SelfOwn, true),
        ("App::Page::save", "page.php", 5, SelfOwn, true),
        ("App::Comparator::save", "page.php", 5, SelfOwn, false),
        ("App::Entity::save", "page.php", 5, Parent, true),
        ("App::Page::save", "page.php", 5, Parent, false),
        // A line outside every type.
        ("App::Comparator::save", "page.php", 1, SelfOwn, true),
        // BookStack's Entity calls a Page method: the owner descends from the caller.
        ("App::Page::chapter", "entity.php", 4, SelfOwn, true),
        ("App::Page::chapter", "entity.php", 4, Parent, false),
        // Past PHPUnit's TestCase a trait's method may be meant; an unrelated class's never is, nor for `parent::`.
        ("App::Helps::help", "test.php", 4, SelfOwn, true),
        ("App::Comparator::assertEquals", "test.php", 4, SelfOwn, false),
        ("App::Helps::help", "test.php", 4, Parent, false),
        // Inside a trait, `$this` is whichever class uses it.
        ("App::Comparator::x", "helps.php", 4, SelfOwn, true),
    ];
    for (qn, file, line, via, expected) in rows {
        let method = php(NodeKind::Method, qn, "m.php", 1, 1);
        let r = uref("caller", &method.name, EdgeKind::Calls.into(), file, Language::Php, line);
        assert_eq!(is_php_method_in_scope(&method, &r, via, &ctx), expected, "{qn} {file}:{line} {via:?}");
    }
}
