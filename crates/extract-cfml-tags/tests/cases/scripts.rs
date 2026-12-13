use crate::*;

#[test]
fn the_first_real_token_decides() {
    for (source, expected) in [
        ("component {}", true),
        ("<cfcomponent></cfcomponent>", false),
        ("\u{feff}\r\n\t // a\n/* b\n c */ <cfset x = 1>", false),
        ("// only a comment", true),
        ("/* unclosed <cfif>", true),
        ("", true),
        ("  \n ", true),
        ("/ <", true),
        ("<!--- note ---> component {}", false),
    ] {
        assert_eq!(is_bare_script_cfml(source), expected, "{source:?}");
    }
}

#[test]
fn component_script_block_method_is_scoped_to_filename() {
    let result = extract_cfml(
        "mod/ModuleConfig.cfc",
        "<cfcomponent>\n<cfscript>\nfunction configure() { return 1; }\n</cfscript>\n</cfcomponent>\n",
        Language::Cfml,
    );
    node(&result, NodeKind::Method, "configure", "ModuleConfig::configure");
}

#[test]
fn script_cfc_and_cfs_stamp_nodes_and_references_with_requested_language() {
    let source = "component {\n function save() { helper(); }\n}\n";
    for (path, language) in [("UserService.cfc", Language::Cfml), ("UserService.cfs", Language::Cfscript)] {
        let result = extract_cfml(path, source, language);
        node(&result, NodeKind::Method, "save", "UserService::save");
        assert!(result.unresolved_references.iter().any(|r| r.reference_name == "helper"));
        assert!(result.nodes.iter().all(|n| n.language == language));
        assert!(result.unresolved_references.iter().all(|r| r.language == Some(language)));
    }
}

#[test]
fn script_calls_preserve_component_method_and_receiver_names() {
    let source = "component extends=\"app.system.Base\" {\n function index(event, rc, prc, userService) {\n  var stamp = now();\n  var lucee = server.keyExists(\"lucee\");\n  var name = getSetting(\"appName\");\n  var users = userService.list();\n  return stamp;\n }\n}\n";
    let result = extract_cfml("system/Handler.cfc", source, Language::Cfml);
    reference(&result, EdgeKind::Calls, "now", 3, "Handler::index");
    reference(&result, EdgeKind::Calls, "server.keyExists", 4, "Handler::index");
    reference(&result, EdgeKind::Calls, "getSetting", 5, "Handler::index");
    reference(&result, EdgeKind::Calls, "userService.list", 6, "Handler::index");
}

#[test]
fn script_component_inheritance_produces_distinct_references() {
    let source = "component extends=\"Base\" implements=\"IFoo,IBar\" {\n function run() {}\n}\n";
    let result = extract_cfml("Handler.cfc", source, Language::Cfml);
    reference(&result, EdgeKind::Extends, "Base", 1, "Handler.cfc::Handler");
    reference(&result, EdgeKind::Implements, "IFoo", 1, "Handler.cfc::Handler");
    reference(&result, EdgeKind::Implements, "IBar", 1, "Handler.cfc::Handler");
}

#[test]
fn create_object_in_tag_expression_instantiates_component() {
    let source = "<cfcomponent>\n<cffunction name=\"process\">\n<cfset var oContext = createObject(\"component\", \"contenscms.core.queue.batchcontext\").init()>\n<cfset oContext.run()>\n<cfset var oRunner = CreateObject('Component', 'contenscms.core.queue.jobrunner')>\n</cffunction>\n</cfcomponent>\n";
    let result = extract_cfml("collection.cfc", source, Language::Cfml);
    reference(&result, EdgeKind::Instantiates, "contenscms.core.queue.batchcontext", 3, "collection::process");
    reference(&result, EdgeKind::Instantiates, "contenscms.core.queue.jobrunner", 5, "collection::process");
    assert!(!result.unresolved_references.iter().any(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        && r.reference_name.eq_ignore_ascii_case("createObject")));
}

#[test]
fn create_object_and_new_chained_calls_keep_constructed_receiver() {
    let source = "component {\n function process() {\n  var oRunner = createObject(\"contenscms.core.queue.jobrunner\").init();\n  var oNew = new contenscms.core.queue.batchcontext().init();\n  var oMap = createObject(\"java\", \"java.util.HashMap\");\n  var oBox = createObject(\"component\", \"testbox.system.TestBox\").init();\n  var oDyn = createObject(\"component\", \"#variables.root#.batchcontext\");\n  var oMix = new contenscms.core.mixin().$init();\n }\n}\n";
    let result = extract_cfml("scriptcollection.cfc", source, Language::Cfml);
    reference(&result, EdgeKind::Instantiates, "contenscms.core.queue.jobrunner", 3, "scriptcollection::process");
    reference(&result, EdgeKind::Calls, "contenscms.core.queue.jobrunner().init", 3, "scriptcollection::process");
    reference(&result, EdgeKind::Calls, "contenscms.core.queue.batchcontext().init", 4, "scriptcollection::process");
    reference(&result, EdgeKind::Calls, "contenscms.core.mixin().$init", 8, "scriptcollection::process");
    reference(&result, EdgeKind::Calls, "createObject", 5, "scriptcollection::process");
    reference(&result, EdgeKind::Calls, "createObject", 7, "scriptcollection::process");
}

#[test]
fn anonymous_script_interfaces_take_the_file_name() {
    let result = walked("services/ISearchable.cfc", "interface { function search(); }");
    node(&result, NodeKind::Interface, "ISearchable", "services/ISearchable.cfc::ISearchable");
}
