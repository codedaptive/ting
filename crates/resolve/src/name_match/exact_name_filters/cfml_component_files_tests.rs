// codechi:test rit
//! The `.cfc` files a CFML component path names (fork `name-matcher.ts:8800-8818`).

use super::cfml_component_files::cfml_component_files;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, Node, NodeKind};

fn class(name: &str, file: &str) -> Node {
    node(&format!("{file}#{name}"), NodeKind::Class, name, name, file, Language::Cfml, 1)
}

/// Each row: the path as written, the file it is written in, and the files it names.
#[test]
fn picks_the_same_directory_or_the_longest_suffix() {
    let ctx = context_of(vec![
        class("Base", "a/Base.cfc"),
        class("Base", "b/Base.cfc"),
        class("one", "framework/one.cfc"),
        class("one", "other/one.cfc"),
        class("One", "FRAMEWORK/Big/One.cfc"),
        // Not a class, or not a `.cfc` file: never named.
        node("f", NodeKind::Function, "Base", "Base", "a/Base.cfc", Language::Cfml, 2),
        class("Base", "a/Base.cfm"),
        // A second class node in a file already named adds nothing.
        class("Base", "a/Base.cfc"),
    ]);
    let rows: [(&str, &str, &[&str]); 10] = [
        ("Base", "a/Main.cfc", &["a/Base.cfc"]),
        // The last segment is looked up case aside (fork name-matcher.ts:8802-8803).
        ("BASE", "a/Main.cfc", &["a/Base.cfc"]),
        ("Framework.ONE", "Application.cfc", &["framework/one.cfc"]),
        ("Base", "c/Main.cfc", &["a/Base.cfc", "b/Base.cfc"]),
        ("framework.one", "Application.cfc", &["framework/one.cfc"]),
        ("framework/one", "Application.cfc", &["framework/one.cfc"]),
        ("x.framework.one", "Application.cfc", &["framework/one.cfc"]),
        ("zzz.one", "Application.cfc", &["framework/one.cfc", "other/one.cfc", "FRAMEWORK/Big/One.cfc"]),
        ("framework.big.One", "Application.cfc", &["FRAMEWORK/Big/One.cfc"]),
        ("..", "Application.cfc", &[]),
    ];
    for (dotted, from, expected) in rows {
        assert_eq!(cfml_component_files(dotted, from, &ctx), expected, "{dotted} from {from}");
    }
}
