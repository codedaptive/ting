use crate::*;

#[test]
fn tag_expressions_emit_calls_from_method_at_original_lines() {
    let source = "<cfcomponent>\n<cffunction name=\"a\">\n<cfset x = b(1)>\n<cfif c(2)></cfif>\n<cfreturn d()>\n</cffunction>\n<cffunction name=\"b\"></cffunction>\n<cffunction name=\"c\"></cffunction>\n<cffunction name=\"d\"></cffunction>\n</cfcomponent>\n";
    let result = extract_cfml("model/Svc.cfc", source, Language::Cfml);
    reference(&result, EdgeKind::Calls, "b", 3, "Svc::a");
    reference(&result, EdgeKind::Calls, "c", 4, "Svc::a");
    reference(&result, EdgeKind::Calls, "d", 5, "Svc::a");
}

#[test]
fn tag_nodes_and_references_keep_cfml_language_and_source_spans() {
    let source = "<cfcomponent>\n<cffunction name=\"a\">\n<cfreturn d()>\n</cffunction>\n</cfcomponent>\n";
    let result = extract_cfml("model/Svc.cfc", source, Language::Cfml);
    let method = result.nodes.iter().find(|n| n.kind == NodeKind::Method && n.name == "a").unwrap();
    assert_eq!((method.start_line, method.end_line), (2, 4));
    reference(&result, EdgeKind::Calls, "d", 3, "Svc::a");
    assert!(result.nodes.iter().all(|n| n.language == Language::Cfml));
    assert!(result.unresolved_references.iter().all(|r| r.language == Some(Language::Cfml)));
}

#[test]
fn processing_directive_preserves_method_and_call_scope() {
    let source = "<cfcomponent>\n<cfprocessingdirective suppresswhitespace=\"true\">\n<cffunction name=\"onRequestStart\">\n<cfset loadConfig()>\n</cffunction>\n<cffunction name=\"loadConfig\"></cffunction>\n</cfprocessingdirective>\n</cfcomponent>\n";
    let result = extract_cfml("Application.cfc", source, Language::Cfml);
    node(&result, NodeKind::Method, "onRequestStart", "Application::onRequestStart");
    node(&result, NodeKind::Method, "loadConfig", "Application::loadConfig");
    reference(&result, EdgeKind::Calls, "loadConfig", 4, "Application::onRequestStart");
}

#[test]
fn hash_elseif_and_loop_condition_calls_are_extracted() {
    let source = "<cfcomponent>\n<cffunction name=\"run\">\n<cfif first()>\n<cfelseif second()>\n</cfif>\n<cfoutput>#render()#</cfoutput>\n<cfloop condition=\"hasNext()\"></cfloop>\n</cffunction>\n</cfcomponent>\n";
    let result = extract_cfml("Worker.cfc", source, Language::Cfml);
    reference(&result, EdgeKind::Calls, "first", 3, "Worker::run");
    reference(&result, EdgeKind::Calls, "second", 4, "Worker::run");
    reference(&result, EdgeKind::Calls, "render", 6, "Worker::run");
    reference(&result, EdgeKind::Calls, "hasNext", 7, "Worker::run");
}

#[test]
fn adjacent_expressions_recover_their_original_columns() {
    let result = walked("p.cfm", "<cfset x = b(1)><cfif c(2)></cfif>\n<cfoutput>#d()#</cfoutput>\n");
    let calls: Vec<_> = result.unresolved_references.iter().map(|r| (r.reference_name.as_str(), r.line, r.column)).collect();
    assert_eq!(calls, [("b", 1, 11), ("c", 1, 22), ("d", 2, 11)]);
    assert!(result.errors.is_empty());
}

#[test]
fn script_locals_keep_their_enclosing_function_as_caller() {
    let result = walked(
        "p.cfm",
        "<cffunction name=\"build\">\n<cfscript>\nvar total = sum(1);\nlog(total);\n</cfscript>\n</cffunction>\n",
    );
    assert_eq!(refs(&result, EdgeKind::Calls), [("sum", "p.cfm::build", 3), ("log", "p.cfm::build", 4)]);
    assert!(result.errors.is_empty());
}
