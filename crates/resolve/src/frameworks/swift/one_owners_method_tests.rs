// codechi:test rit
use super::one_owners_method::one_owners_method;
use ::resolve_base::context::MemoryContext;
use crate::frameworks::test_support::target;
use ::shared::NodeKind;

#[test]
fn zut_regex_once_u1_request_boundary_unicode_and_multiline() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("App/Handlers.swift", "func show(req: RequestExtra) {}\nfunc show(\n req: Requesté) {}\n");
    let mut decoy = target("show", NodeKind::Method, "App/Handlers.swift");
    decoy.id = "decoy".into();
    decoy.end_line = 1;
    let mut request = decoy.clone();
    request.id = "request".into();
    request.start_line = 2;
    request.end_line = 3;
    assert_eq!(one_owners_method(&[decoy, request], |_| "Owner".into(), &ctx), Some("request".into()));
}

#[test]
fn zut_request_overload_precedes_earlier_overloads_and_different_owners_are_ambiguous() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "App/Handlers.swift",
        "func show(value: String) {}\n\n\nfunc show(req: Request) {}\n",
    );
    let mut first = target("show", NodeKind::Method, "App/Handlers.swift");
    first.id = "first".into();
    first.qualified_name = "Owner::show".into();
    first.end_line = 1;
    let mut request = first.clone();
    request.id = "request".into();
    request.start_line = 4;
    request.end_line = 4;
    let owner =
        |node: &::shared::Node| node.qualified_name.rsplit_once("::").unwrap().0.to_string();
    assert_eq!(
        one_owners_method(&[first.clone(), request.clone()], owner, &ctx),
        Some("request".into())
    );
    request.qualified_name = "Other::show".into();
    assert_eq!(one_owners_method(&[first, request], owner, &ctx), None);
}
