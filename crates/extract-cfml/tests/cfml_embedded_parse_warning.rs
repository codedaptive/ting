// codechi:test rit
mod support;

use extract_cfml::cfml::extract_cfml;
use shared::{EdgeKind, Language, NodeKind, Severity};
use support::{node, reference};

#[test]
fn zit_query_parse_warning_names_block_and_preserves_symbols_and_calls() {
    let source = "<cfcomponent output=\"false\">\n\t<cffunction name=\"getPages\" access=\"public\" returntype=\"query\">\n\t\t<cfargument name=\"a\" type=\"boolean\" required=\"true\">\n\t\t<cfargument name=\"b\" type=\"boolean\" required=\"true\">\n\t\t<cfset var q = \"\">\n\t\t<cfquery name=\"q\" datasource=\"#dsn#\">\n\t\t\tSELECT <cfif arguments.a EQV arguments.b>COUNT(*)<cfelse>p.*</cfif>\n\t\t\tFROM pages p\n\t\t\tWHERE p.site = <cfqueryparam value=\"#getSiteId()#\" cfsqltype=\"cf_sql_integer\">\n\t\t</cfquery>\n\t\t<cfreturn q>\n\t</cffunction>\n\t<cffunction name=\"getSiteId\" access=\"public\" returntype=\"numeric\">\n\t\t<cfreturn 1>\n\t</cffunction>\n</cfcomponent>\n";
    let result = extract_cfml("appsettingsdao.cfc", source, Language::Cfml);
    node(&result, NodeKind::Class, "appsettingsdao", "appsettingsdao.cfc::appsettingsdao");
    node(&result, NodeKind::Method, "getPages", "appsettingsdao::getPages");
    node(&result, NodeKind::Method, "getSiteId", "appsettingsdao::getSiteId");
    reference(&result, EdgeKind::Calls, "getSiteId", 9, "appsettingsdao::getPages");
    assert_eq!(result.errors.len(), 1, "{:?}", result.errors);
    let error = &result.errors[0];
    assert_eq!(error.severity, Severity::Warning);
    assert_eq!(error.code.as_deref(), Some("partial_parse"));
    assert_eq!(error.line, Some(6));
    assert!(error.message.contains("<cfquery> at line 6"));
    assert!(!error.message.contains("no symbols") && !error.message.contains("contributes nothing"));
}

#[test]
fn zit_script_parse_warning_names_block_and_preserves_method() {
    let source = "<cfcomponent output=\"false\">\n\t<cffunction name=\"build\" access=\"public\" returntype=\"any\">\n\t\t<cfscript>\n\t\t\tdoThing(1, ;\n\t\t\tother();\n\t\t</cfscript>\n\t\t<cfreturn this>\n\t</cffunction>\n</cfcomponent>\n";
    let result = extract_cfml("svc.cfc", source, Language::Cfml);
    node(&result, NodeKind::Method, "build", "svc::build");
    assert_eq!(result.errors.len(), 1, "{:?}", result.errors);
    let error = &result.errors[0];
    assert_eq!(error.severity, Severity::Warning);
    assert_eq!(error.code.as_deref(), Some("partial_parse"));
    assert_eq!(error.line, Some(3));
    assert!(error.message.contains("<cfscript> at line 3"));
}
