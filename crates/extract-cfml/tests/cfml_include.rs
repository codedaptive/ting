// codechi:test rit
mod support;

use extract_cfml::cfml::extract_cfml;
use shared::{EdgeKind, Language, NodeKind, ReferenceKind};
use support::{node, reference};

#[test]
fn zit_component_tag_includes_create_scoped_imports() {
    let source = "<cfcomponent output=\"false\">\n<cffunction name=\"init\"><cfreturn this></cffunction>\n<cfinclude template=\"formlistshared.cfm\">\n<cfinclude template=\"../shared/helpers.cfm\">\n<CFINCLUDE TEMPLATE=\"Upper.cfm\">\n<cfinclude template=bare.cfm>\n</cfcomponent>\n";
    let result = extract_cfml("app/core/baseform.cfc", source, Language::Cfml);
    node(&result, NodeKind::Import, "formlistshared.cfm", "baseform::formlistshared.cfm");
    reference(&result, EdgeKind::Imports, "formlistshared.cfm", 3, "app/core/baseform.cfc::baseform");
    reference(&result, EdgeKind::Imports, "../shared/helpers.cfm", 4, "app/core/baseform.cfc::baseform");
    reference(&result, EdgeKind::Imports, "Upper.cfm", 5, "app/core/baseform.cfc::baseform");
    reference(&result, EdgeKind::Imports, "bare.cfm", 6, "app/core/baseform.cfc::baseform");
}

#[test]
fn zit_function_nested_tag_include_belongs_to_method() {
    let source = "<cfcomponent>\n<cffunction name=\"render\">\n<cfif arguments.full>\n<cfinclude template=\"formlistshared.cfm\" />\n</cfif>\n</cffunction>\n</cfcomponent>\n";
    let result = extract_cfml("app/core/report.cfc", source, Language::Cfml);
    node(&result, NodeKind::Import, "formlistshared.cfm", "report::render::formlistshared.cfm");
    reference(&result, EdgeKind::Imports, "formlistshared.cfm", 4, "report::render");
}

#[test]
fn zit_template_tag_includes_belong_to_file_scope() {
    let source = "<cfinclude template=\"core/formlistshared.cfm\">\n<cfif x><cfinclude template=\"/app/shared/helpers.cfm\"></cfif>\n";
    let result = extract_cfml("app/page.cfm", source, Language::Cfml);
    reference(&result, EdgeKind::Imports, "core/formlistshared.cfm", 1, "app/page.cfm");
    reference(&result, EdgeKind::Imports, "/app/shared/helpers.cfm", 2, "app/page.cfm");
}

#[test]
fn zit_runtime_tag_include_paths_and_cfmodule_do_not_create_import_nodes() {
    let source = "<cfcomponent>\n<cffunction name=\"render\">\n<cfinclude template=\"#variables.view#\">\n<cfinclude template=\"#variables.dir#/helpers.cfm\">\n<cfmodule template=\"formlistshared.cfm\">\n</cffunction>\n</cfcomponent>\n";
    let result = extract_cfml("app/core/report.cfc", source, Language::Cfml);
    assert!(!result.nodes.iter().any(|n| n.kind == NodeKind::Import));
    assert!(!result.unresolved_references.iter().any(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports)));
}

#[test]
fn zit_runtime_script_include_paths_do_not_create_imports() {
    let source = "component {\n function other() {\n  cfinclude(template=variables.view);\n  include \"#variables.view#\";\n  include \"#variables.dir#/helpers.cfm\";\n }\n}\n";
    let result = extract_cfml("app/core/scriptform.cfc", source, Language::Cfml);
    assert!(!result.nodes.iter().any(|n| n.kind == NodeKind::Import));
    assert!(!result.unresolved_references.iter().any(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports)));
    assert!(!result.unresolved_references.iter().any(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && r.reference_name.eq_ignore_ascii_case("cfinclude")));
}

#[test]
fn zit_script_include_forms_are_imports_not_calls() {
    let source = "component {\n include \"formlistshared.cfm\";\n function render() {\n  include \"../shared/helpers.cfm\";\n  cfinclude(template=\"upper.cfm\");\n  cfinclude(\"bare.cfm\");\n  CFINCLUDE( TEMPLATE = 'formlistshared.cfm' );\n }\n function other() {\n  include template=\"formlistshared.cfm\";\n }\n}\n";
    let result = extract_cfml("app/core/scriptform.cfc", source, Language::Cfml);
    reference(&result, EdgeKind::Imports, "../shared/helpers.cfm", 4, "scriptform::render");
    reference(&result, EdgeKind::Imports, "upper.cfm", 5, "scriptform::render");
    reference(&result, EdgeKind::Imports, "bare.cfm", 6, "scriptform::render");
    reference(&result, EdgeKind::Imports, "formlistshared.cfm", 7, "scriptform::render");
    reference(&result, EdgeKind::Imports, "formlistshared.cfm", 10, "scriptform::other");
    assert!(!result.unresolved_references.iter().any(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && r.reference_name.eq_ignore_ascii_case("cfinclude")));
}
