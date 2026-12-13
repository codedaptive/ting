//! Resolve's JS-family self-target rule over the whole extractor and resolver (`Graph`): a call written on something
//! other than the caller's own object does not bind to the caller (fork 4fdda779 `isCollapsedNonRecursion`
//! name-matcher.ts:4423-4427; `isJsGlobalSelf` :4352). Case 5 is the JavaScript `self` case. Each test is an
//! integration test: extract's JavaScript extractor makes the nodes and references, and resolve binds them.
//!
//! Cases 1 and 4 (TypeScript receivers that are not the caller) are below, and cases 2 and 3 (`this.<field>` calls),
//! which a real index binds (fork `matchTsThisFieldCall`, name-matcher.ts:30821-30881, instance-method at 0.85).

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;

/// Whether `Service`'s method `register` in `file` has a `calls` edge to itself.
fn register_calls_itself(g: &Graph, file: &str) -> bool {
    let ids: Vec<_> = g
        .nodes()
        .iter()
        .filter(|n| n.file_path == file && n.name == "register" && n.qualified_name.starts_with("Service"))
        .map(|n| n.id.clone())
        .collect();
    assert_eq!(ids.len(), 1, "one Service register in {file}: {:?}", g.named("register"));
    g.all_edges().iter().any(|e| e.kind == EdgeKind::Calls && e.source == ids[0] && e.target == ids[0])
}

/// The references named `name` that nothing resolved.
fn unresolved_named(g: &Graph, name: &str) -> usize {
    g.failed().iter().filter(|r| r.reference_name == name).count()
}

/// The `calls` edges out of `Service::register` in `file`, as (target qualified name, confidence, resolvedBy), sorted.
fn calls_out_of_register(g: &Graph, file: &str) -> Vec<(String, Option<f64>, Option<String>)> {
    let from: Vec<_> = g
        .nodes()
        .iter()
        .filter(|n| n.file_path == file && n.name == "register" && n.qualified_name.starts_with("Service"))
        .collect();
    assert_eq!(from.len(), 1, "one Service register in {file}: {:?}", g.named("register"));
    let mut out: Vec<_> = g
        .all_edges()
        .iter()
        .filter(|e| e.source == from[0].id && e.kind == EdgeKind::Calls)
        .filter_map(|e| {
            let target = g.nodes().iter().find(|n| n.id == e.target)?;
            let meta = e.metadata.as_ref();
            Some((
                target.qualified_name.clone(),
                meta.and_then(|m| m.get("confidence")?.as_f64()),
                meta.and_then(|m| Some(m.get("resolvedBy")?.as_str()?.to_string())),
            ))
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn instance_method(target: &str) -> (String, Option<f64>, Option<String>) {
    (target.to_string(), Some(0.85), Some("instance-method".to_string()))
}

pub(crate) const CASES: &[crate::Case] = &[
    // Case 5: in JavaScript, `self` written only as a receiver is the global `self`, not the caller; the same file
    // binding `var self = this;` makes `self` the caller's object, so the self edge stays. The second half shows the edge
    // exists, so the first half's refusal is the rule and not a missing reference.
    ("rit_javascript_self_is_the_caller_only_when_the_file_binds_it_to_this", || {
        let global = "class Service {\n    register() {\n        self.register();\n    }\n}\n";
        let g = Graph::index(&[("src/service.js", global)]);
        assert!(!register_calls_itself(&g, "src/service.js"));
        let bound = "var self = this;\nclass Service {\n    register() {\n        self.register();\n    }\n}\n";
        let g = Graph::index(&[("src/service.js", bound)]);
        assert!(register_calls_itself(&g, "src/service.js"));
    }),
    // Case 1: in TypeScript, `scheduler.shared.register()` is a call on another object; it gives `Service::register` no
    // self edge. The fork leaves the call unresolved, and so does Tessera.
    ("rit_typescript_call_on_another_objects_member_is_not_a_self_call", || {
        let src = "class Service {\n    register() {\n        scheduler.shared.register();\n    }\n}\n";
        let g = Graph::index(&[("src/service.ts", src)]);
        assert!(!register_calls_itself(&g, "src/service.ts"));
        assert_eq!(g.failed().len(), 1, "the one call stays unresolved: {:?}", g.failed());
    }),
    // Case 4: in TypeScript, `this.a.b.register()` with `a: Service` is two links from the caller, which never count as
    // the caller's own object, so the self edge is refused. The index records the call under the bare name `register`,
    // which only `Service::register` carries: the reference reaching `failed` is the rule refusing it.
    ("rit_typescript_two_links_from_this_are_not_a_self_call", || {
        let src = "class Service {\n    a: Service;\n    b: Service;\n    register() {\n        this.a.b.register();\n    }\n}\n";
        let g = Graph::index(&[("src/service.ts", src)]);
        assert!(!register_calls_itself(&g, "src/service.ts"));
        assert_eq!(unresolved_named(&g, "register"), 1, "the call is refused, not missing: {:?}", g.failed());
    }),
    // Case 2a: in TypeScript, `this.next.register()` where the class declares `next: Service` is a call on the caller's
    // own kind of object, so the self edge stays, bound through the field's declared type.
    ("rit_typescript_this_field_of_the_callers_own_type_keeps_the_self_edge", || {
        let src = "class Service {\n    next: Service;\n    register() {\n        this.next.register();\n    }\n}\n";
        let g = Graph::index(&[("src/service.ts", src)]);
        assert_eq!(calls_out_of_register(&g, "src/service.ts"), [instance_method("Service::register")], "unresolved {:?}", g.failed());
    }),
    // Case 2b: the same call with `next: Other` binds to `Other::register`, never to the caller.
    ("rit_typescript_this_field_of_another_type_binds_that_types_method", || {
        let src = "class Other {\n    register() {}\n}\nclass Service {\n    next: Other;\n    register() {\n        this.next.register();\n    }\n}\n";
        let g = Graph::index(&[("src/service.ts", src)]);
        assert_eq!(calls_out_of_register(&g, "src/service.ts"), [instance_method("Other::register")], "unresolved {:?}", g.failed());
    }),
    // Case 3: a field typed by `this.child = new Service()` in the constructor is the caller's own type, so
    // `this.child.register()` keeps the self edge.
    ("rit_typescript_this_field_assigned_in_the_constructor_keeps_the_self_edge", || {
        let src = "class Service {\n    constructor() {\n        this.child = new Service();\n    }\n    register() {\n        this.child.register();\n    }\n}\n";
        let g = Graph::index(&[("src/service.ts", src)]);
        assert_eq!(calls_out_of_register(&g, "src/service.ts"), [instance_method("Service::register")], "unresolved {:?}", g.failed());
    }),
];
