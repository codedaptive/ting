// codechi:test zut
//! `local_export_aliases`: export clauses and CommonJS member exports.

use super::local_export_aliases::local_export_aliases;

fn pairs(content: &str) -> Vec<(String, String)> {
    local_export_aliases(content)
}

fn p(exported: &str, local: &str) -> (String, String) {
    (exported.to_string(), local.to_string())
}

#[test]
fn a_local_export_clause_binds_each_specifier() {
    assert_eq!(
        pairs("export { realImpl as alias, other };\n"),
        [p("alias", "realImpl"), p("other", "other")]
    );
    assert_eq!(pairs("export { a }\nconst b = 1;"), [p("a", "a")]);
}

#[test]
fn a_clause_with_from_is_a_re_export_and_type_specifiers_carry_no_call() {
    assert!(pairs("export { a } from './x';\n").is_empty());
    assert!(pairs("export { type T, type U };\n").is_empty());
    assert_eq!(pairs("export { type T, v };\n"), [p("v", "v")]);
}

#[test]
fn commonjs_member_assignments_bind_a_function_class_or_name() {
    let src = "exports.setCharset = function setCharset(a) {};\nmodule.exports.x = impl;\nexports.Router = class Router {};\n";
    assert_eq!(
        pairs(src),
        [
            p("setCharset", "setCharset"),
            p("x", "impl"),
            p("Router", "Router")
        ]
    );
}

#[test]
fn an_anonymous_class_expression_binds_nothing() {
    assert!(pairs("exports.A = class extends Base {};\n").is_empty());
    assert!(pairs("exports.f = function () {};\n").is_empty());
}

#[test]
fn a_module_exports_object_binds_its_shorthand_and_renamed_entries() {
    assert_eq!(
        pairs("module.exports = { parse, format: formatDate };"),
        [p("parse", "parse"), p("format", "formatDate")]
    );
    assert!(pairs("module.exports = { a: () => 1 };").is_empty());
}
