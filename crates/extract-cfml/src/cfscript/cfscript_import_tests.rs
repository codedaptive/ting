// codechi:test rit
//! The module each cfscript import form names, and the forms that name none.

use super::cfscript_import;
use super::test_support::with_first;
use ::extract_base::tree_sitter::WalkSource;

fn module(source: &str, kind: &str) -> Option<(String, String)> {
    with_first(source, kind, |n, s| cfscript_import(n, &WalkSource::utf8(s)).map(|i| (i.module_name, i.signature)))
}

#[test]
fn zut_cfscript_import_reads_include_statement_forms() {
    let got = module("  include \"formlistshared.cfm\";  ", "include_statement");
    assert_eq!(got, Some(("formlistshared.cfm".into(), "include \"formlistshared.cfm\";".into())));
    let got = module("include template=\"y.cfm\";", "include_statement");
    assert_eq!(got.map(|g| g.0).as_deref(), Some("y.cfm"));
    assert_eq!(module("include \"#variables.view#\";", "include_statement"), None);
    assert_eq!(module("include \"#variables.dir#/helpers.cfm\";", "include_statement"), None);
}

#[test]
fn zut_cfscript_import_reads_cfinclude_calls_and_refuses_other_calls() {
    let got = module("cfinclude(template=\"upper.cfm\");", "call_expression");
    assert_eq!(got, Some(("upper.cfm".into(), "cfinclude(template=\"upper.cfm\")".into())));
    assert_eq!(module("cfinclude(template=variables.view);", "call_expression"), None);
    assert_eq!(module("helper(\"upper.cfm\");", "call_expression"), None);
}

#[test]
fn zut_cfscript_import_reads_dotted_and_string_import_statements() {
    let got = module("import com.foo.Bar;", "import_statement");
    assert_eq!(got, Some(("com.foo.Bar".into(), "import com.foo.Bar;".into())));
    let got = module("import \"java:java.util.ArrayList\";", "import_statement");
    assert_eq!(got.map(|g| g.0).as_deref(), Some("java:java.util.ArrayList"));
}
