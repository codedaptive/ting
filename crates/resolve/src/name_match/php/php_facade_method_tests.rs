// codechi:test zit
//! The method a Laravel facade hands a static call on to (fork `name-matcher.ts:9397-9410`).

use super::php_facade_method::php_facade_method;
use super::php_fixture::{decl, php, project};
use ::shared::NodeKind;

fn facade(class: &str, parent: &str, returned: &str) -> String {
    format!(
        "<?php\nnamespace App\\Facades;\nuse Illuminate\\Support\\Facades\\Facade;\nuse App\\Services\\Payments;\nclass {class} extends {parent} {{\n    protected static function getFacadeAccessor() {{\n        return {returned};\n    }}\n}}\n"
    )
}

/// Each row: the facade, the method name and the id of the method it hands on to.
#[test]
fn the_class_the_accessor_returns() {
    let files = [
        ("pay.php", facade("Pay", "Facade", "Payments::class")),
        ("cache.php", facade("Cache", "Facade", "'cache'")),
        ("plain.php", facade("Plain", "Base", "Payments::class")),
        ("bare.php", "<?php\nnamespace App\\Facades;\nclass Bare extends \\Illuminate\\Facade {\n}\n".to_string()),
        ("payments.php", "<?php\nnamespace App\\Services;\nclass Payments {\n    function charge() {}\n}\n".to_string()),
    ];
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
    let mut nodes = vec![
        php(NodeKind::Class, "App\\Facades::Bare", "bare.php", 3, 4),
        php(NodeKind::Class, "App\\Services::Payments", "payments.php", 3, 5),
        php(NodeKind::Method, "App\\Services::Payments::charge", "payments.php", 4, 4),
    ];
    for (class, file) in [("Pay", "pay.php"), ("Cache", "cache.php"), ("Plain", "plain.php")] {
        nodes.push(php(NodeKind::Class, &format!("App\\Facades::{class}"), file, 5, 9));
        nodes.push(php(NodeKind::Method, &format!("App\\Facades::{class}::getFacadeAccessor"), file, 6, 8));
    }
    let ctx = project(&files, nodes);
    let rows = [
        ("App\\Facades::Pay", "charge", Some("App\\Services::Payments::charge")),
        ("App\\Facades::Pay", "refund", None),
        // A container key names no class.
        ("App\\Facades::Cache", "charge", None),
        // Not a facade: its supertype is no `::Facade`.
        ("App\\Facades::Plain", "charge", None),
        // A facade with no accessor of its own.
        ("App\\Facades::Bare", "charge", None),
    ];
    for (qn, name, expected) in rows {
        let found = php_facade_method(&decl(&ctx, qn), name, &ctx);
        assert_eq!(found.map(|m| m.id), expected.map(String::from), "{qn} {name}");
    }
}
