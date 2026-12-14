//! CFML receiver, component path and constructed-call resolution over an in-memory project.
//! Component and receiver types are looked up by the name as written (`get_nodes_by_name`); only a bare component in a
//! constructed call (`zit_constructed_bare_component_call`) depends on the fork's case-insensitive lookup
//! (`shared_nodes_by_lower_name`, in `component_by_name`).

use ::resolve_driver::ReferenceResolver;
use resolve_context_memory::MemoryContext;
use resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

fn node(kind: NodeKind, name: &str, qualified: &str, file: &str, language: Language, start: u32, end: u32) -> Node {
    Node {
        id: format!("{}:{file}:{qualified}:{start}", kind.as_str()),
        kind, name: name.into(), qualified_name: qualified.into(), file_path: file.into(), language,
        start_line: start, end_line: end, start_column: 0, end_column: 0,
        docstring: None, signature: None, visibility: None, is_exported: None, is_async: None,
        is_static: None, is_abstract: None, decorators: None, type_parameters: None, return_type: None, updated_at: 0,
    }
}

fn component(file: &str, language: Language, end: u32) -> Node {
    let name = file.rsplit('/').next().unwrap().strip_suffix(".cfc").unwrap();
    node(NodeKind::Class, name, &format!("{file}::{name}"), file, language, 1, end)
}

fn method(owner: &str, name: &str, file: &str, language: Language, start: u32, end: u32) -> Node {
    node(NodeKind::Method, name, &format!("{owner}::{name}"), file, language, start, end)
}

fn project(files: &[(&str, &str)], nodes: &[Node]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (file, text) in files { ctx.add_file(file, text); }
    for n in nodes { ctx.add_node(n.clone()); }
    ctx
}

fn target(ctx: &MemoryContext, from: &Node, name: &str, kind: EdgeKind, line: u32) -> Option<String> {
    let r = UnresolvedRef {
        from_node_id: from.id.clone(), reference_name: name.into(), reference_kind: ReferenceKind::Edge(kind),
        line, column: 0, file_path: from.file_path.clone(), language: from.language,
        candidates: None, row_id: None, name_tail: None,
    };
    let resolver = ReferenceResolver::new(ctx);
    let resolved = resolver.resolve_one(&r)?;
    let edges = resolver.create_edges(&[resolved]);
    let edge = edges.iter().find(|edge| edge.kind == kind)?;
    ctx.get_node_by_id(&edge.target).map(|n| n.qualified_name)
}

fn typed_call(text: &str, language: Language, call: &str, line: u32, start: u32, end: u32) {
    let file = "handlers/Main.cfc";
    let from = method("Main", "go", file, language, start, end);
    let nodes = [
        component(file, language, text.lines().count() as u32), from.clone(),
        component("svc/UserService.cfc", language, 3), component("svc/OrderService.cfc", language, 3),
        method("UserService", "save", "svc/UserService.cfc", language, 2, 2),
        method("OrderService", "save", "svc/OrderService.cfc", language, 2, 2),
    ];
    let ctx = project(&[(file, text), ("svc/UserService.cfc", "component {\n function save() {}\n}\n"),
        ("svc/OrderService.cfc", "component {\n function save() {}\n}\n")], &nodes);
    assert_eq!(target(&ctx, &from, call, EdgeKind::Calls, line).as_deref(), Some("UserService::save"));
}

macro_rules! typed_cases {
    ($( $(#[$meta:meta])* $test:ident: ($text:expr, $lang:expr, $call:expr, $line:expr, $start:expr, $end:expr); )*) => {
        pub(crate) const TYPED_CASES: &[crate::Case] = &[
            $((stringify!($test), || { typed_call($text, $lang, $call, $line, $start, $end); }),)*
        ];
    };
}

typed_cases! {
    // cfml-receiver-inference.test.ts:71
    zit_receiver_new: ("component {\n function go() {\n var svc = new UserService();\n return svc.save();\n }\n}\n", Language::Cfscript, "svc.save", 4, 2, 5);
    // cfml-receiver-inference.test.ts:71
    zit_receiver_new_dotted: ("component {\n function go() {\n svc = new model.UserService();\n return svc.save();\n }\n}\n", Language::Cfscript, "svc.save", 4, 2, 5);
    // cfml-receiver-inference.test.ts:91
    zit_receiver_create_object: ("component {\n function go() {\n svc = createObject(\"component\", \"core.dao.UserService\");\n return svc.save();\n }\n}\n", Language::Cfscript, "svc.save", 4, 2, 5);
    // cfml-receiver-inference.test.ts:91
    zit_receiver_create_object_single: ("component {\n function go() {\n svc = CreateObject(\"core.dao.UserService\");\n return svc.save();\n }\n}\n", Language::Cfscript, "svc.save", 4, 2, 5);
    // cfml-receiver-inference.test.ts:110
    zit_receiver_typed_parameter: ("component {\n function go(required UserService svc) {\n return svc.save();\n }\n}\n", Language::Cfscript, "svc.save", 3, 2, 4);
    // cfml-receiver-inference.test.ts:124
    zit_receiver_tag_argument: ("<cfcomponent>\n<cffunction name=\"go\">\n<cfargument name=\"svc\" type=\"model.UserService\">\n<cfset x = svc.save()>\n</cffunction>\n</cfcomponent>\n", Language::Cfml, "svc.save", 4, 2, 5);
    // cfml-receiver-inference.test.ts:124
    zit_receiver_tag_argument_reversed: ("<cfcomponent>\n<cffunction name=\"go\">\n<cfargument type=\"model.UserService\" name=\"svc\">\n<cfset x = svc.save()>\n</cffunction>\n</cfcomponent>\n", Language::Cfml, "svc.save", 4, 2, 5);
    // cfml-receiver-inference.test.ts:158
    zit_receiver_injected_property: ("component {\n property name=\"svc\" inject=\"UserService\";\n function go() {\n return variables.svc.save();\n }\n}\n", Language::Cfscript, "variables.svc.save", 4, 3, 5);
    // none: new case; fork name-matcher.ts:23485-23502
    zit_receiver_local_scope: ("component {\n function go() {\n var svc = new UserService();\n return local.svc.save();\n }\n}\n", Language::Cfscript, "local.svc.save", 4, 2, 5);
}

fn untyped_call(receiver: &str, expected: Option<&str>) {
    let file = "handlers/Main.cfc";
    let text = format!("component {{\n function go() {{\n return {receiver}.keyExists();\n }}\n}}\n");
    let from = method("Main", "go", file, Language::Cfscript, 2, 4);
    let helper = "lib/StructHelper.cfc";
    let ctx = project(&[(file, &text), (helper, "component {\n function keyExists() {}\n}\n")], &[
        component(file, Language::Cfscript, 5), from.clone(), component(helper, Language::Cfscript, 3),
        method("StructHelper", "keyExists", helper, Language::Cfscript, 2, 2),
    ]);
    assert_eq!(target(&ctx, &from, &format!("{receiver}.keyExists"), EdgeKind::Calls, 3).as_deref(), expected);
}

macro_rules! untyped_cases {
    ($( $(#[$meta:meta])* $test:ident: ($receiver:expr, $expected:expr); )*) => {
        pub(crate) const UNTYPED_CASES: &[crate::Case] = &[
            $((stringify!($test), || { untyped_call($receiver, $expected); }),)*
        ];
    };
}
untyped_cases! {
    // cfml-call-scope.test.ts:73
    zit_untyped_server_is_not_project_method: ("server", None);
    // cfml-call-scope.test.ts:73
    zit_untyped_receiver_names_owner: ("structHelper", Some("StructHelper::keyExists"));
}

fn bare_call(file: &str, text: &str, method_name: &str, parent: bool, expected: Option<&str>) {
    let from = if file.ends_with(".cfm") {
        node(NodeKind::File, "index.cfm", file, file, Language::Cfml, 1, 1)
    } else { method("Main", "go", file, Language::Cfml, 2, 4) };
    let caller = if file.ends_with(".cfc") { Some(component(file, Language::Cfml, 5)) } else { None };
    let base = component("base/BaseService.cfc", Language::Cfml, 3);
    let mut nodes = vec![from.clone(), base.clone(), method("BaseService", method_name, "base/BaseService.cfc", Language::Cfml, 2, 2)];
    if let Some(c) = &caller { nodes.push(c.clone()); }
    let base_text = format!("component {{\n function {method_name}() {{}}\n}}\n");
    let ctx = project(&[(file, text), ("base/BaseService.cfc", &base_text)], &nodes);
    if parent { ctx.record_supertype(&caller.unwrap().id, &base.id); }
    let line = if file.ends_with(".cfm") { 1 } else { 3 };
    assert_eq!(target(&ctx, &from, method_name, EdgeKind::Calls, line).as_deref(), expected);
}

fn path_target(source: &str, text: &str, reference: &str, kind: EdgeKind, target_file: &str, extra: Option<&str>) {
    let from = if kind == EdgeKind::Extends { component(source, Language::Cfml, 1) }
        else { method("Main", "go", source, Language::Cfml, 2, 4) };
    let mut nodes = vec![from.clone(), component(target_file, Language::Cfml, 1)];
    let mut files = vec![(source, text), (target_file, "<cfcomponent></cfcomponent>\n")];
    if let Some(other) = extra {
        nodes.push(component(other, Language::Cfml, 1));
        files.push((other, "<cfcomponent></cfcomponent>\n"));
    }
    let ctx = project(&files, &nodes);
    let expected = format!("{target_file}::{}", target_file.rsplit('/').next().unwrap().strip_suffix(".cfc").unwrap());
    assert_eq!(target(&ctx, &from, reference, kind, if kind == EdgeKind::Extends { 1 } else { 3 }), Some(expected));
}

fn constructed_call(reference: &str, source_line: &str, target_file: &str, owner: &str, has_method: bool, expected: Option<&str>) {
    let file = "core/dao/Main.cfc";
    let text = format!("<cfcomponent>\n<cffunction name=\"go\">\n{source_line}\n</cffunction>\n</cfcomponent>\n");
    let from = method("Main", "go", file, Language::Cfml, 2, 4);
    let mut nodes = vec![component(file, Language::Cfml, 5), from.clone(), component(target_file, Language::Cfml, 3),
        component("other/Other.cfc", Language::Cfml, 3), method("Other", "init", "other/Other.cfc", Language::Cfml, 2, 2)];
    if has_method { nodes.push(method(owner, "init", target_file, Language::Cfml, 2, 2)); }
    let ctx = project(&[(file, &text), (target_file, "<cfcomponent>\n<cffunction name=\"init\"></cffunction>\n</cfcomponent>\n"),
        ("other/Other.cfc", "<cfcomponent>\n<cffunction name=\"init\"></cffunction>\n</cfcomponent>\n")], &nodes);
    assert_eq!(target(&ctx, &from, reference, EdgeKind::Calls, 3).as_deref(), expected);
}

pub(crate) const CASES: &[crate::Case] = &[
    // fork name-matcher.ts:25440-25542 (receiver-word score); cfml-extractor.ts:742-760 (cfquery delegation)
    ("zit_cfquery_argument_receiver_calls", || {
        let file = "core/dao/SpeakerDAO.cfc";
        let text = "<cfcomponent>\n<cffunction name=\"createNewSpeaker\">\n<cfargument name=\"speaker\" type=\"any\">\n<cfquery name=\"qPutSpeaker\">\nSELECT #ARGUMENTS.speaker.getSpeakerId()# AS speakerId,\n<cfqueryparam value=\"#ARGUMENTS.speaker.getFirstName()#\" cfsqltype=\"cf_sql_varchar\">\n</cfquery>\n</cffunction>\n</cfcomponent>\n";
        let from = method("SpeakerDAO", "createNewSpeaker", file, Language::Cfml, 2, 8);
        let speaker = "core/beans/Speaker.cfc";
        let session = "core/beans/Session.cfc";
        let nodes = [component(file, Language::Cfml, 9), from.clone(),
            component(speaker, Language::Cfml, 4), component(session, Language::Cfml, 4),
            method("Speaker", "getSpeakerId", speaker, Language::Cfml, 2, 2),
            method("Speaker", "getFirstName", speaker, Language::Cfml, 3, 3),
            method("Session", "getSpeakerId", session, Language::Cfml, 2, 2),
            method("Session", "getFirstName", session, Language::Cfml, 3, 3)];
        let ctx = project(&[(file, text),
            (speaker, "<cfcomponent>\n<cffunction name=\"getSpeakerId\"></cffunction>\n<cffunction name=\"getFirstName\"></cffunction>\n</cfcomponent>\n"),
            (session, "<cfcomponent>\n<cffunction name=\"getSpeakerId\"></cffunction>\n<cffunction name=\"getFirstName\"></cffunction>\n</cfcomponent>\n")], &nodes);
        for (reference, line, expected) in [
            ("ARGUMENTS.speaker.getSpeakerId", 5, "Speaker::getSpeakerId"),
            ("ARGUMENTS.speaker.getFirstName", 6, "Speaker::getFirstName"),
        ] {
            assert_eq!(target(&ctx, &from, reference, EdgeKind::Calls, line).as_deref(), Some(expected), "{reference}");
        }
    }),
    // cfml-call-scope.test.ts:73
    ("zit_bare_component_call_rejects_unrelated_method", || {
        bare_call("handlers/Main.cfc", "<cfcomponent>\n<cffunction name=\"go\">\n<cfset x = now()>\n</cffunction>\n</cfcomponent>\n", "now", false, None);
    }),
    // cfml-call-scope.test.ts:73
    // An unrelated component's `init` beside the parent's, in the caller's own directory: only the `extends` chain can
    // pick the parent's.
    ("zit_bare_component_call_reaches_parent", || {
        let file = "handlers/Main.cfc";
        let text = "<cfcomponent extends=\"base.BaseService\">\n<cffunction name=\"go\">\n<cfset x = init()>\n</cffunction>\n</cfcomponent>\n";
        let from = method("Main", "go", file, Language::Cfml, 2, 4);
        let caller = component(file, Language::Cfml, 5);
        let base = component("base/BaseService.cfc", Language::Cfml, 3);
        let other = "handlers/OtherService.cfc";
        let nodes = [from.clone(), caller.clone(), base.clone(), component(other, Language::Cfml, 3),
            method("BaseService", "init", "base/BaseService.cfc", Language::Cfml, 2, 2),
            method("OtherService", "init", other, Language::Cfml, 2, 2)];
        let init = "component {\n function init() {}\n}\n";
        let ctx = project(&[(file, text), ("base/BaseService.cfc", init), (other, init)], &nodes);
        ctx.record_supertype(&caller.id, &base.id);
        assert_eq!(target(&ctx, &from, "init", EdgeKind::Calls, 3).as_deref(), Some("BaseService::init"));
    }),
    // cfml-call-scope.test.ts:73
    ("zit_bare_template_call_is_not_component_scoped", || {
        bare_call("views/index.cfm", "<cfset x = now()>\n", "now", false, Some("BaseService::now"));
    }),
    // cfml-inheritance-resolution.test.ts:150
    ("zit_dotted_extends_path", || {
        path_target("Application.cfc", "<cfcomponent extends=\"framework.one\"></cfcomponent>\n", "framework.one", EdgeKind::Extends, "framework/one.cfc", Some("other/one.cfc"));
    }),
    // cfml-inheritance-resolution.test.ts:127
    ("zit_relative_extends_path", || {
        path_target("examples/sub/app.cfc", "<cfcomponent extends=\"../base\"></cfcomponent>\n", "../base", EdgeKind::Extends, "examples/base.cfc", Some("other/base.cfc"));
    }),
    // cfml-create-object.test.ts:96
    ("zit_create_object_component_path", || {
        path_target("handlers/Main.cfc", "<cfcomponent>\n<cffunction name=\"go\">\n<cfset x = createObject('component','core.dao.UserDAO')>\n</cffunction>\n</cfcomponent>\n", "core.dao.UserDAO", EdgeKind::Instantiates, "core/dao/UserDAO.cfc", Some("other/UserDAO.cfc"));
    }),
    // cfml-inheritance-resolution.test.ts:110
    ("zit_component_path_skips_test_suite", || {
        path_target("contens/model/page.cfc", "<cfcomponent extends=\"contenscms.core.basecore\"></cfcomponent>\n", "contenscms.core.basecore", EdgeKind::Extends, "contens/core/basecore.cfc", Some("tests/unit/contenscms/core/basecore.cfc"));
    }),
    // cfml-create-object.test.ts:106
    ("zit_constructed_dotted_call", || {
        constructed_call("core.beans.Datasource().init", "<cfset x = createObject('component','core.beans.Datasource').init()>\n", "core/beans/Datasource.cfc", "Datasource", true, Some("Datasource::init"));
    }),
    // cfml-create-object.test.ts:106
    ("zit_constructed_bare_component_call", || {
        constructed_call("UserDAO().init", "<cfset x = new UserDAO().init()>\n", "core/dao/UserDAO.cfc", "UserDAO", true, Some("UserDAO::init"));
    }),
    // cfml-create-object.test.ts:106
    ("zit_constructed_call_missing_method_does_not_guess", || {
        constructed_call("core.beans.Datasource().init", "<cfset x = createObject('component','core.beans.Datasource').init()>\n", "core/beans/Datasource.cfc", "Datasource", false, None);
    }),
];
