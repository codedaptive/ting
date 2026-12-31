// codechi:test zit
//! A PHP type's own method of a name (fork `findOwnMethod`, `name-matcher.ts:31087-31095`).

use super::php_fixture::{php, project};
use super::php_own_method::php_own_method;
use ::shared::NodeKind;

/// Each row: the class (qualified name), the method name, and the id of the method found.
#[test]
fn exact_owner_first_then_owner_by_name_never_a_substring() {
    let ctx = project(
        &[],
        vec![
            php(NodeKind::Class, "App::Logger", "log.php", 2, 20),
            php(NodeKind::Method, "Logger::log", "log.php", 3, 4),
            php(NodeKind::Method, "App::Logger::log", "log.php", 5, 6),
            php(NodeKind::Method, "Outer::Logger::flush", "log.php", 7, 8),
            php(NodeKind::Method, "App::FileLogger::write", "log.php", 9, 10),
            php(NodeKind::Function, "App::Logger::close", "log.php", 11, 12),
        ],
    );
    let rows = [
        ("App::Logger", "log", Some("App::Logger::log")),
        ("App::Logger", "flush", Some("Outer::Logger::flush")),
        ("App::Logger", "close", None),
        ("App::Logger", "missing", None),
        ("X::Logger", "write", None),
    ];
    for (qn, name, expected) in rows {
        let cls = php(NodeKind::Class, qn, "log.php", 2, 20);
        assert_eq!(php_own_method(&cls, name, &ctx).map(|m| m.id), expected.map(String::from), "{qn} {name}");
    }
}
