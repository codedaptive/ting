// codechi:test rit
mod support;

use extract_cfml::cfml::extract_cfml;
use shared::{EdgeKind, Language, NodeKind};
use support::{node, reference};

#[test]
fn zit_tag_expressions_emit_calls_from_method_at_original_lines() {
    let source = "<cfcomponent>\n<cffunction name=\"a\">\n<cfset x = b(1)>\n<cfif c(2)></cfif>\n<cfreturn d()>\n</cffunction>\n<cffunction name=\"b\"></cffunction>\n<cffunction name=\"c\"></cffunction>\n<cffunction name=\"d\"></cffunction>\n</cfcomponent>\n";
    let result = extract_cfml("model/Svc.cfc", source, Language::Cfml);
    reference(&result, EdgeKind::Calls, "b", 3, "Svc::a");
    reference(&result, EdgeKind::Calls, "c", 4, "Svc::a");
    reference(&result, EdgeKind::Calls, "d", 5, "Svc::a");
}

#[test]
fn zit_tag_nodes_and_references_keep_cfml_language_and_source_spans() {
    let source = "<cfcomponent>\n<cffunction name=\"a\">\n<cfreturn d()>\n</cffunction>\n</cfcomponent>\n";
    let result = extract_cfml("model/Svc.cfc", source, Language::Cfml);
    let method = result.nodes.iter().find(|n| n.kind == NodeKind::Method && n.name == "a").unwrap();
    assert_eq!((method.start_line, method.end_line), (2, 4));
    reference(&result, EdgeKind::Calls, "d", 3, "Svc::a");
    assert!(result.nodes.iter().all(|n| n.language == Language::Cfml));
    assert!(result.unresolved_references.iter().all(|r| r.language == Some(Language::Cfml)));
}

#[test]
fn zit_processing_directive_preserves_method_and_call_scope() {
    let source = "<cfcomponent>\n<cfprocessingdirective suppresswhitespace=\"true\">\n<cffunction name=\"onRequestStart\">\n<cfset loadConfig()>\n</cffunction>\n<cffunction name=\"loadConfig\"></cffunction>\n</cfprocessingdirective>\n</cfcomponent>\n";
    let result = extract_cfml("Application.cfc", source, Language::Cfml);
    node(&result, NodeKind::Method, "onRequestStart", "Application::onRequestStart");
    node(&result, NodeKind::Method, "loadConfig", "Application::loadConfig");
    reference(&result, EdgeKind::Calls, "loadConfig", 4, "Application::onRequestStart");
}

#[test]
fn zit_interface_and_component_implements_reference_are_extracted() {
    let iface = extract_cfml("model/ISearchable.cfc", "<cfinterface>\n<cffunction name=\"search\" access=\"public\"></cffunction>\n</cfinterface>\n", Language::Cfml);
    node(&iface, NodeKind::Interface, "ISearchable", "model/ISearchable.cfc::ISearchable");
    let component = extract_cfml("model/Catalog.cfc", "<cfcomponent implements=\"ISearchable\">\n<cffunction name=\"search\" access=\"public\"></cffunction>\n</cfcomponent>\n", Language::Cfml);
    reference(&component, EdgeKind::Implements, "ISearchable", 1, "model/Catalog.cfc::Catalog");
}

#[test]
fn zit_hash_elseif_and_loop_condition_calls_are_extracted() {
    let source = "<cfcomponent>\n<cffunction name=\"run\">\n<cfif first()>\n<cfelseif second()>\n</cfif>\n<cfoutput>#render()#</cfoutput>\n<cfloop condition=\"hasNext()\"></cfloop>\n</cffunction>\n</cfcomponent>\n";
    let result = extract_cfml("Worker.cfc", source, Language::Cfml);
    reference(&result, EdgeKind::Calls, "first", 3, "Worker::run");
    reference(&result, EdgeKind::Calls, "second", 4, "Worker::run");
    reference(&result, EdgeKind::Calls, "render", 6, "Worker::run");
    reference(&result, EdgeKind::Calls, "hasNext", 7, "Worker::run");
}
