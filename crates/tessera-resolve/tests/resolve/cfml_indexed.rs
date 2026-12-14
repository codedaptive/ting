//! CFML fork resolution cases over hand-made nodes and references in a MemoryContext. Component nodes are qualified
//! by file and methods by component, as in the fork's CFML extractor. A method's same-directory include reaches its
//! file rather than an import node. The relative namesake, missing mapped path and self-inclusion assertions check only
//! that particular edges do not exist; they can pass without resolving the written paths. The relative namesake test
//! passes on no edge today; its positive counterpart is ignored until relative include receivers are ported.
//! Other ports cover negative inheritance, a negative inferred call, tag calls and implements. The fork's
//! cfml-receiver-inference.test.ts:173 calls `destroyEverything`, which no component declares, so it cannot fail on the
//! type rule; the port calls `cancel`, which OrderService declares, so it can.
//!
//! Dotted and relative component paths, construction, inferred receivers and component-scope call filtering are in
//! `cfml_receivers`. Include paths beyond the cases above need resolver code not yet ported; in particular the fork's
//! resolution of an include's written path from the including file's directory or the web root. Runtime-built paths and extraction-only node,
//! reference and warning assertions belong to extract; index health belongs to sync. Extraction and a real
//! store cross crate boundaries.

use ::resolve_driver::ReferenceResolver;
use resolve_context_memory::MemoryContext;
use resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

fn node(kind: NodeKind, name: &str, qualified: &str, file: &str, start: u32, end: u32) -> Node {
    Node {
        id: format!("{}:{file}:{qualified}:{start}", kind.as_str()),
        kind,
        name: name.into(),
        qualified_name: qualified.into(),
        file_path: file.into(),
        language: Language::Cfml,
        start_line: start,
        end_line: end,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

fn component(file: &str, kind: NodeKind, end: u32) -> Node {
    let name = file.rsplit('/').next().unwrap().strip_suffix(".cfc").unwrap();
    node(kind, name, &format!("{file}::{name}"), file, 1, end)
}

fn project(files: &[(&str, &str)], nodes: &[Node]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (file, text) in files { ctx.add_file(file, text); }
    for n in nodes { ctx.add_node(n.clone()); }
    ctx
}

fn resolved_node(ctx: &MemoryContext, from: &Node, name: &str, kind: EdgeKind, line: u32) -> Option<Node> {
    let r = UnresolvedRef {
        from_node_id: from.id.clone(), reference_name: name.into(),
        reference_kind: ReferenceKind::Edge(kind), line, column: 0,
        file_path: from.file_path.clone(), language: Language::Cfml,
        candidates: None, row_id: None, name_tail: None,
    };
    let resolver = ReferenceResolver::new(ctx);
    let resolved = resolver.resolve_one(&r)?;
    let edges = resolver.create_edges(&[resolved]);
    let edge = edges.iter().find(|edge| edge.kind == kind)?;
    ctx.get_node_by_id(&edge.target)
}

fn edge_target(ctx: &MemoryContext, from: &Node, name: &str, kind: EdgeKind, line: u32) -> Option<String> {
    resolved_node(ctx, from, name, kind, line).map(|n| n.file_path)
}

fn inheritance(files: &[(&str, &str)], source: &str, reference: &str, kind: EdgeKind, interface: Option<&str>) -> Option<String> {
    let nodes: Vec<Node> = files.iter().map(|(file, text)| {
        component(file, if interface == Some(*file) { NodeKind::Interface } else { NodeKind::Class }, text.lines().count() as u32)
    }).collect();
    let ctx = project(files, &nodes);
    edge_target(&ctx, nodes.iter().find(|n| n.file_path == source).unwrap(), reference, kind, 1)
}

fn include_target(file: &str, text: &str, from_name: &str, start: u32, end: u32, reference: &str, line: u32, targets: &[(&str, &str)]) -> Option<String> {
    let kind = if from_name == file { NodeKind::File } else if from_name.contains("::") { NodeKind::Method } else { NodeKind::Class };
    let name = if kind == NodeKind::File { file.rsplit('/').next().unwrap() } else { from_name.rsplit("::").next().unwrap() };
    let qualified = if kind == NodeKind::Class { format!("{file}::{name}") } else { from_name.to_string() };
    let from = node(kind, name, &qualified, file, start, end);
    let mut nodes = vec![from.clone()];
    for (path, _) in targets {
        nodes.push(node(NodeKind::File, path.rsplit('/').next().unwrap(), path, path, 1, 1));
    }
    let mut files = vec![(file, text)];
    files.extend_from_slice(targets);
    edge_target(&project(&files, &nodes), &from, reference, EdgeKind::Imports, line)
}

pub(crate) const CASES: &[crate::Case] = &[
    // cfml-inheritance-resolution.test.ts:76
    ("zit_no_uncorroborated_directory", || {
        let files = [("lib/TestCase.cfc", "component {}\n"), ("tests/MyTest.cfc", "component extends=\"mxunit.framework.TestCase\" {}\n")];
        assert_eq!(inheritance(&files, "tests/MyTest.cfc", "mxunit.framework.TestCase", EdgeKind::Extends, None), None);
    }),
    // cfml-inheritance-resolution.test.ts:85
    ("zit_no_edge_on_directory_tie", || {
        let files = [("a/models/User.cfc", "component {}\n"), ("b/models/User.cfc", "component {}\n"), ("handlers/Main.cfc", "component extends=\"models.User\" {}\n")];
        assert_eq!(inheritance(&files, "handlers/Main.cfc", "models.User", EdgeKind::Extends, None), None);
    }),
    // cfml-inheritance-resolution.test.ts:157
    ("zit_dotted_call_is_not_component_path", || {
        let text = "component {\n  function go() { return variables.dsn.getName(); }\n}\n";
        let caller = node(NodeKind::Method, "go", "Caller::go", "svc/Caller.cfc", 2, 2);
        let ctx = project(&[("util/getName.cfc", "component {}\n"), ("svc/Caller.cfc", text)], &[component("util/getName.cfc", NodeKind::Class, 1), component("svc/Caller.cfc", NodeKind::Class, 3), caller.clone()]);
        assert_eq!(edge_target(&ctx, &caller, "variables.dsn.getName", EdgeKind::Calls, 2), None);
    }),
    // cfml-include.test.ts:125
    ("zit_method_include", || {
        let text = "<cfcomponent>\n\t<cffunction name=\"render\">\n\t\t<cfif arguments.full>\n\t\t\t<cfinclude template=\"formlistshared.cfm\" />\n\t\t</cfif>\n\t\t<cfinclude template=\"#variables.view#\">\n\t\t<cfinclude template=\"#variables.dir#/helpers.cfm\">\n\t\t<cfmodule template=\"formlistshared.cfm\">\n\t</cffunction>\n</cfcomponent>\n";
        assert_eq!(include_target("app/core/report.cfc", text, "report::render", 2, 9, "formlistshared.cfm", 4, &[("app/core/formlistshared.cfm", "<cffunction name=\"checkRightsPartPrepare\"></cffunction>\n")]).as_deref(), Some("app/core/formlistshared.cfm"));
    }),
    // cfml-include.test.ts:153. This checks only that the namesake is not reached; it passes on no edge today.
    ("zit_relative_include_not_namesake", || {
        let text = "<cfcomponent output=\"false\">\n\t<cffunction name=\"init\"><cfreturn this></cffunction>\n\t<cfinclude template=\"formlistshared.cfm\">\n\t<cfinclude template=\"../shared/helpers.cfm\">\n\t<CFINCLUDE TEMPLATE=\"Upper.cfm\">\n\t<cfinclude template=bare.cfm>\n</cfcomponent>\n";
        let targets = [("app/shared/helpers.cfm", "<cfset x = 1>\n"), ("other/shared/helpers.cfm", "<cfset x = 1>\n")];
        assert_ne!(include_target("app/core/baseform.cfc", text, "baseform", 1, 7, "../shared/helpers.cfm", 4, &targets).as_deref(), Some("other/shared/helpers.cfm"));
    }),
    // cfml-include.test.ts:157
    ("zit_include_not_self", || {
        let text = "<cfinclude template=\"../../wheels/public/wheels.cfm\">\n";
        assert_eq!(include_target("app/views/wheels/wheels.cfm", text, "app/views/wheels/wheels.cfm", 1, 1, "../../wheels/public/wheels.cfm", 1, &[]), None);
    }),
    // cfml-include.test.ts:157-158
    ("zit_include_targets_file_not_import_node", || {
        let text = "<cfcomponent>\n\t<cffunction name=\"render\">\n\t\t<cfif arguments.full>\n\t\t\t<cfinclude template=\"formlistshared.cfm\" />\n\t\t</cfif>\n\t\t<cfinclude template=\"#variables.view#\">\n\t\t<cfinclude template=\"#variables.dir#/helpers.cfm\">\n\t\t<cfmodule template=\"formlistshared.cfm\">\n\t</cffunction>\n</cfcomponent>\n";
        let from = node(NodeKind::Method, "render", "report::render", "app/core/report.cfc", 2, 9);
        let import = node(NodeKind::Import, "formlistshared.cfm", "report::render::formlistshared.cfm", "app/core/report.cfc", 4, 4);
        let template = node(NodeKind::File, "formlistshared.cfm", "app/core/formlistshared.cfm", "app/core/formlistshared.cfm", 1, 1);
        let ctx = project(&[("app/core/report.cfc", text), ("app/core/formlistshared.cfm", "<cffunction name=\"checkRightsPartPrepare\"></cffunction>\n")], &[component("app/core/report.cfc", NodeKind::Class, 10), from.clone(), import, template]);
        assert_eq!(resolved_node(&ctx, &from, "formlistshared.cfm", EdgeKind::Imports, 4).map(|n| (n.kind, n.file_path)), Some((NodeKind::File, "app/core/formlistshared.cfm".into())));
    }),
    // cfml-include.test.ts:157-159
    ("zit_template_mapped_include_does_not_target_import", || {
        let one = node(NodeKind::File, "one.cfm", "app/one.cfm", "app/one.cfm", 1, 1);
        let run = node(NodeKind::Method, "run", "runtests::run", "app/core/runtests.cfc", 2, 4);
        let nodes = [one.clone(), component("app/core/runtests.cfc", NodeKind::Class, 5), run, node(NodeKind::Import, "/mapped/runner.cfm", "/mapped/runner.cfm", "app/one.cfm", 1, 1), node(NodeKind::Import, "/mapped/runner.cfm", "runtests::run::/mapped/runner.cfm", "app/core/runtests.cfc", 3, 3)];
        let files = [("app/one.cfm", "<cfinclude template=\"/mapped/runner.cfm\">\n"), ("app/core/runtests.cfc", "component {\n\tfunction run() {\n\t\tinclude \"/mapped/runner.cfm\";\n\t}\n}\n")];
        let ctx = project(&files, &nodes);
        assert_eq!(resolved_node(&ctx, &one, "/mapped/runner.cfm", EdgeKind::Imports, 1).map(|n| n.qualified_name), None);
    }),
    // cfml-receiver-inference.test.ts:173
    ("zit_no_call_when_inferred_type_lacks_method", || {
        // The fork's destroyEverything fixture names a method no component declares; the competing method makes this fail on a bad guess.
        let user = "component {\n  function save(any u) { return u; }\n}\n";
        let order = "component {\n  function cancel() { return 1; }\n}\n";
        let text = "component {\n  function go() {\n    var svc = new UserService();\n    return svc.cancel();\n  }\n}\n";
        let from = node(NodeKind::Method, "go", "Wrong::go", "handlers/Wrong.cfc", 2, 5);
        let nodes = [component("svc/UserService.cfc", NodeKind::Class, 3), component("svc/OrderService.cfc", NodeKind::Class, 3), component("handlers/Wrong.cfc", NodeKind::Class, 6), node(NodeKind::Method, "save", "UserService::save", "svc/UserService.cfc", 2, 2), node(NodeKind::Method, "cancel", "OrderService::cancel", "svc/OrderService.cfc", 2, 2), from.clone()];
        let ctx = project(&[("svc/UserService.cfc", user), ("svc/OrderService.cfc", order), ("handlers/Wrong.cfc", text)], &nodes);
        assert_eq!(resolved_node(&ctx, &from, "svc.cancel", EdgeKind::Calls, 4).map(|n| n.qualified_name), None);
    }),
    // cfml-tag-calls.test.ts:72
    ("zit_tag_expression_calls", || {
        let text = "<cfcomponent>\n\t<cffunction name=\"a\">\n\t\t<cfset x = b(1)>\n\t\t<cfif c(2)></cfif>\n\t\t<cfreturn d()>\n\t</cffunction>\n\t<cffunction name=\"b\"></cffunction>\n\t<cffunction name=\"c\"></cffunction>\n\t<cffunction name=\"d\"></cffunction>\n</cfcomponent>\n";
        let file = "model/Svc.cfc";
        let from = node(NodeKind::Method, "a", "Svc::a", file, 2, 6);
        let nodes = vec![component(file, NodeKind::Class, 10), from.clone(), node(NodeKind::Method, "b", "Svc::b", file, 7, 7), node(NodeKind::Method, "c", "Svc::c", file, 8, 8), node(NodeKind::Method, "d", "Svc::d", file, 9, 9)];
        let ctx = project(&[(file, text)], &nodes);
        for (name, line, qualified) in [("b", 3, "Svc::b"), ("c", 4, "Svc::c"), ("d", 5, "Svc::d")] {
            assert_eq!(resolved_node(&ctx, &from, name, EdgeKind::Calls, line).map(|n| n.qualified_name).as_deref(), Some(qualified), "{name}");
        }
    }),
    // cfml-tag-calls.test.ts:76
    ("zit_processing_directive_method_call", || {
        let text = "<cfcomponent>\n\t<cfprocessingdirective suppresswhitespace=\"true\">\n\t\t<cffunction name=\"onRequestStart\">\n\t\t\t<cfset loadConfig()>\n\t\t</cffunction>\n\t\t<cffunction name=\"loadConfig\"></cffunction>\n\t</cfprocessingdirective>\n</cfcomponent>\n";
        let file = "Application.cfc";
        let from = node(NodeKind::Method, "onRequestStart", "Application::onRequestStart", file, 3, 5);
        let ctx = project(&[(file, text)], &[component(file, NodeKind::Class, 8), from.clone(), node(NodeKind::Method, "loadConfig", "Application::loadConfig", file, 6, 6)]);
        assert_eq!(resolved_node(&ctx, &from, "loadConfig", EdgeKind::Calls, 4).map(|n| n.qualified_name).as_deref(), Some("Application::loadConfig"));
    }),
    // cfml-tag-calls.test.ts:80
    ("zit_tag_implements_interface", || {
        let files = [("model/ISearchable.cfc", "<cfinterface>\n\t<cffunction name=\"search\" access=\"public\"></cffunction>\n</cfinterface>\n"), ("model/Catalog.cfc", "<cfcomponent implements=\"ISearchable\">\n\t<cffunction name=\"search\" access=\"public\"></cffunction>\n</cfcomponent>\n")];
        assert_eq!(inheritance(&files, "model/Catalog.cfc", "ISearchable", EdgeKind::Implements, Some("model/ISearchable.cfc")).as_deref(), Some("model/ISearchable.cfc"));
    }),
];

pub(crate) const IGNORED: &[crate::Case] = &[
    // cfml-include.test.ts:118
    // Ignored: "gap: relative include not ported (fork cfml-include.test.ts:118)"
    ("zit_relative_include_reaches_its_target", || {
        let text = "<cfcomponent output=\"false\">\n\t<cffunction name=\"init\"><cfreturn this></cffunction>\n\t<cfinclude template=\"formlistshared.cfm\">\n\t<cfinclude template=\"../shared/helpers.cfm\">\n\t<CFINCLUDE TEMPLATE=\"Upper.cfm\">\n\t<cfinclude template=bare.cfm>\n</cfcomponent>\n";
        let targets = [("app/shared/helpers.cfm", "<cfset x = 1>\n"), ("other/shared/helpers.cfm", "<cfset x = 1>\n")];
        assert_eq!(include_target("app/core/baseform.cfc", text, "baseform", 1, 7, "../shared/helpers.cfm", 4, &targets).as_deref(), Some("app/shared/helpers.cfm"));
    }),
];
