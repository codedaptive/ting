// codechi:test rit
//! Self-field recursion, fork name-matcher.ts:4429-4445.

use super::is_collapsed_self_recursion::is_collapsed_self_recursion;
use ::resolve_base::{context::MemoryContext, types::UnresolvedRef};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn check(links: &[&str], qualified: &str, class_name: &str, end_line: u32, source: &str, caller: bool) -> bool {
    let mut ctx = MemoryContext::default();
    for (id, kind, name, qname, start, end) in [
        ("class", NodeKind::Class, class_name, class_name, 1, end_line),
        ("caller", NodeKind::Method, "register", qualified, 2, 3),
    ] {
        if id == "caller" && !caller { continue; }
        ctx.add_node(Node {
            id: id.into(), kind, name: name.into(), qualified_name: qname.into(), file_path: "a.ts".into(),
            language: Language::Typescript, start_line: start, end_line: end, start_column: 0, end_column: 0,
            docstring: None, signature: None, visibility: None, is_exported: None, is_async: None,
            is_static: None, is_abstract: None, decorators: None, type_parameters: None, return_type: None, updated_at: 0,
        });
    }
    ctx.add_file("a.ts", source);
    let r = UnresolvedRef {
        from_node_id: "caller".into(), reference_name: "register".into(), reference_kind: EdgeKind::Calls.into(),
        line: 3, column: 0, file_path: "a.ts".into(), language: Language::Typescript,
        candidates: None, row_id: None, name_tail: None,
    };
    is_collapsed_self_recursion(&links.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(), &r, &ctx)
}

#[test]
fn zut_zero_links_is_not_recursion() { assert!(!check(&[], "Service::register", "Service", 4, "class Service {\n next: Service;\n register() {}\n}", true)); }
#[test]
fn zut_two_links_is_not_recursion() { assert!(!check(&["next", "next"], "Service::register", "Service", 4, "class Service {\n next: Service;\n register() {}\n}", true)); }
#[test]
fn zut_call_link_is_not_recursion() { assert!(!check(&["next()"], "Service::register", "Service", 4, "class Service {\n next: Service;\n register() {}\n}", true)); }
#[test]
fn zut_missing_caller_is_not_recursion() { assert!(!check(&["next"], "Service::register", "Service", 4, "class Service {\n next: Service;\n register() {}\n}", false)); }
#[test]
fn zut_no_owner_separator_is_not_recursion() { assert!(!check(&["next"], "register", "Service", 4, "class Service {\n next: Service;\n register() {}\n}", true)); }
#[test]
fn zut_separator_at_zero_is_not_recursion() { assert!(!check(&["next"], "::register", "Service", 4, "class Service {\n next: Service;\n register() {}\n}", true)); }
#[test]
fn zut_class_name_must_match_owner() { assert!(!check(&["next"], "Service::register", "Other", 4, "class Other {\n next: Service;\n register() {}\n}", true)); }
#[test]
fn zut_class_must_span_reference() { assert!(!check(&["next"], "Service::register", "Service", 2, "class Service {\n next: Service;\n register() {}\n}", true)); }

mod integration {
    use super::*;

    #[test]
    fn zit_pin_regex_once_annotation_escapes_fields_and_crosses_lines() {
        assert!(check(&["n$xt"], "Service::register", "Service", 4, "class Service {\nnAxt: Other; n$xt: Service;\nregister() {}\n}", true));
        assert!(!check(&["n$xt"], "Service::register", "Service", 4, "class Service {\nnAxt: Service; n$xt: Other;\nregister() {}\n}", true));
    }

    #[test]
    fn zit_pin_regex_once_annotation_patterns_follow_each_field() {
        let body = "class Service {\nfirst: Service; second: Other;\nregister() {}\n}";
        assert!(check(&["first"], "Service::register", "Service", 4, body, true));
        assert!(!check(&["second"], "Service::register", "Service", 4, body, true));
    }

    #[test]
    fn zit_pin_regex_once_construction_patterns_escape_and_follow_each_field() {
        let body = "class Service {\nthis.nAxt = new Other(); this.n$xt = new Service(); this.other = new Other();\nregister() {}\n}";
        assert!(check(&["n$xt"], "Service::register", "Service", 4, body, true));
        assert!(!check(&["other"], "Service::register", "Service", 4, body, true));
    }

    #[test]
    fn zit_field_typed_as_owner() { assert!(check(&["next"], "Service::register", "Service", 4, "class Service {\n next: Service;\n register() {}\n}", true)); }
    #[test]
    fn zit_private_field_typed_as_owner() { assert!(check(&["#next"], "Service::register", "Service", 4, "class Service {\n #next: Service;\n register() {}\n}", true)); }
    #[test]
    fn zit_optional_field_typed_as_owner() { assert!(check(&["next"], "Service::register", "Service", 4, "class Service {\n next?: Service;\n register() {}\n}", true)); }
    #[test]
    fn zit_definite_field_typed_as_owner() { assert!(check(&["next"], "Service::register", "Service", 4, "class Service {\n next!: Service;\n register() {}\n}", true)); }
    #[test]
    fn zit_constructed_field_typed_as_owner() { assert!(check(&["next"], "Service::register", "Service", 4, "class Service {\n this.next = new Service();\n register() {}\n}", true)); }
    #[test]
    fn zit_other_type_is_not_recursion() { assert!(!check(&["next"], "Service::register", "Service", 4, "class Service {\n next: Other;\n register() {}\n}", true)); }
    #[test]
    fn zit_nested_owner_last_segment() { assert!(check(&["next"], "pkg::Service::register", "Service", 4, "class Service {\n next: Service;\n register() {}\n}", true)); }
    #[test]
    fn zit_field_outside_class_is_not_declaration() { assert!(!check(&["next"], "Service::register", "Service", 3, "class Service {\n register() {}\n}\n next: Service;", true)); }
    #[test]
    #[ignore = "fork bug, fix after parity: a field declaration in a comment is not a real field"]
    fn zit_comment_declaration_does_not_prove_recursion() { assert!(!check(&["next"], "Service::register", "Service", 4, "class Service {\n // next: Service;\n register() {}\n}", true)); }
}
