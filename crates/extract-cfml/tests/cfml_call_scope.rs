// codechi:test rit
mod support;

use extract_cfml::cfml::extract_cfml;
use shared::{EdgeKind, Language};
use support::reference;

#[test]
fn zit_script_calls_preserve_component_method_and_receiver_names() {
    let source = "component extends=\"app.system.Base\" {\n function index(event, rc, prc, userService) {\n  var stamp = now();\n  var lucee = server.keyExists(\"lucee\");\n  var name = getSetting(\"appName\");\n  var users = userService.list();\n  return stamp;\n }\n}\n";
    let result = extract_cfml("system/Handler.cfc", source, Language::Cfml);
    reference(&result, EdgeKind::Calls, "now", 3, "Handler::index");
    reference(&result, EdgeKind::Calls, "server.keyExists", 4, "Handler::index");
    reference(&result, EdgeKind::Calls, "getSetting", 5, "Handler::index");
    reference(&result, EdgeKind::Calls, "userService.list", 6, "Handler::index");
}

#[test]
fn zit_variables_scoped_call_retains_full_receiver() {
    let source = "component {\n function handle() {\n  return variables.svc.save(1);\n }\n}\n";
    let result = extract_cfml("handlers/Fielded.cfc", source, Language::Cfml);
    reference(&result, EdgeKind::Calls, "variables.svc.save", 3, "Fielded::handle");
}

#[test]
fn zit_script_component_inheritance_produces_distinct_references() {
    let source = "component extends=\"Base\" implements=\"IFoo,IBar\" {\n function run() {}\n}\n";
    let result = extract_cfml("Handler.cfc", source, Language::Cfml);
    reference(&result, EdgeKind::Extends, "Base", 1, "Handler.cfc::Handler");
    reference(&result, EdgeKind::Implements, "IFoo", 1, "Handler.cfc::Handler");
    reference(&result, EdgeKind::Implements, "IBar", 1, "Handler.cfc::Handler");
}
