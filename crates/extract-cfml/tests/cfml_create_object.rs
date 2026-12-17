// codechi:test rit
mod support;

use extract_cfml::cfml::extract_cfml;
use shared::{EdgeKind, Language, ReferenceKind};
use support::reference;

#[test]
fn zit_create_object_in_tag_expression_instantiates_component() {
    let source = "<cfcomponent>\n<cffunction name=\"process\">\n<cfset var oContext = createObject(\"component\", \"contenscms.core.queue.batchcontext\").init()>\n<cfset oContext.run()>\n<cfset var oRunner = CreateObject('Component', 'contenscms.core.queue.jobrunner')>\n</cffunction>\n</cfcomponent>\n";
    let result = extract_cfml("collection.cfc", source, Language::Cfml);
    reference(&result, EdgeKind::Instantiates, "contenscms.core.queue.batchcontext", 3, "collection::process");
    reference(&result, EdgeKind::Instantiates, "contenscms.core.queue.jobrunner", 5, "collection::process");
    assert!(!result.unresolved_references.iter().any(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && r.reference_name.eq_ignore_ascii_case("createObject")));
}

#[test]
fn zit_create_object_and_new_chained_calls_keep_constructed_receiver() {
    let source = "component {\n function process() {\n  var oRunner = createObject(\"contenscms.core.queue.jobrunner\").init();\n  var oNew = new contenscms.core.queue.batchcontext().init();\n  var oMap = createObject(\"java\", \"java.util.HashMap\");\n  var oBox = createObject(\"component\", \"testbox.system.TestBox\").init();\n  var oDyn = createObject(\"component\", \"#variables.root#.batchcontext\");\n  var oMix = new contenscms.core.mixin().$init();\n }\n}\n";
    let result = extract_cfml("scriptcollection.cfc", source, Language::Cfml);
    reference(&result, EdgeKind::Instantiates, "contenscms.core.queue.jobrunner", 3, "scriptcollection::process");
    reference(&result, EdgeKind::Calls, "contenscms.core.queue.jobrunner().init", 3, "scriptcollection::process");
    reference(&result, EdgeKind::Calls, "contenscms.core.queue.batchcontext().init", 4, "scriptcollection::process");
    reference(&result, EdgeKind::Calls, "contenscms.core.mixin().$init", 8, "scriptcollection::process");
    reference(&result, EdgeKind::Calls, "createObject", 5, "scriptcollection::process");
    reference(&result, EdgeKind::Calls, "createObject", 7, "scriptcollection::process");
}
