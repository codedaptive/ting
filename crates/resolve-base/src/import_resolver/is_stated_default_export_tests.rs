// codechi:test zit
//! `is_stated_default_export`: the fork's `isStatedDefaultExport` (import-resolver.ts:369-374 at 4fdda779).

use super::is_stated_default_export::is_stated_default_export;
use super::test_fixture::{decl, project};
use ::shared::NodeKind;

#[test]
fn zut_a_node_is_stated_only_where_its_file_says_so() {
    // (label, file, source, the node's kind, name and line, expected)
    let rows = [
        ("a component outside the JS family", "App.vue", "<script>export default {}</script>\n", NodeKind::Component, "App", 1, true),
        ("a function outside the JS family", "App.vue", "<script>export default {}</script>\n", NodeKind::Function, "setup", 1, false),
        ("anything in a declaration file", "types/index.d.ts", "export function f(): void;\n", NodeKind::Function, "f", 1, true),
        ("the declaration the statement writes", "page.ts", "export function loader() {}\nexport default function Page() {}\n", NodeKind::Function, "Page", 2, true),
        ("a neighbour of the declaration", "page.ts", "export function loader() {}\nexport default function Page() {}\n", NodeKind::Function, "loader", 1, false),
        ("the name module.exports binds", "lib.js", "exports.helper = function helper() {};\nfunction main() {}\nmodule.exports = main;\n", NodeKind::Function, "main", 2, true),
        ("a member export beside module.exports", "lib.js", "exports.helper = function helper() {};\nfunction main() {}\nmodule.exports = main;\n", NodeKind::Function, "helper", 1, false),
        ("a module that forwards another", "fwd.js", "module.exports = require('./real');\nfunction first() {}\n", NodeKind::Function, "first", 2, false),
        ("the guess under an anonymous default", "anon.ts", "export function first() {}\nexport default function () {}\n", NodeKind::Function, "first", 1, false),
        ("the guess with no default at all", "plain.ts", "export function first() {}\n", NodeKind::Function, "first", 1, false),
    ];
    let mut failures = Vec::new();
    for (label, file, source, kind, name, line, expected) in rows {
        let node = decl(kind, name, file, line, true);
        let ctx = project(&[(file, source)], vec![node.clone()]);
        if is_stated_default_export(&node, &ctx) != expected {
            failures.push(label);
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
