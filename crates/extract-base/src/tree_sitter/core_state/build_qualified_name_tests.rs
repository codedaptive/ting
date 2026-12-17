// codechi:test zit
//! `build_qualified_name`: the qualified name from the semantic scope only, never the file path
//! (f2b04c92 tree-sitter.ts:2205-2225). Each scope is a real node created on the context, then pushed.

use crate::tree_sitter::test_context::with_context;
use crate::tree_sitter::test_support::Config;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::NodeExtra;
use ::shared::NodeKind;
use ::tree_sitter::Node;

fn open_scope(ctx: &mut ExtractorContext, name: &str, syntax: Node) -> String {
    let index = ctx
        .create_node(NodeKind::Class, name, syntax, NodeExtra::default())
        .expect("scope node");
    let id = ctx.result.nodes[index].id.clone();
    ctx.push_scope(id.clone());
    id
}

// tree-sitter.ts:2220-2224: the file node on the stack contributes nothing, so a file-level name stands alone.
#[test]
fn the_file_scope_adds_nothing_to_the_name() {
    let name = with_context("fn f() {}", &Config::default(), |ctx, _| ctx.build_qualified_name("m"));
    assert_eq!(name, "m");
}

// tree-sitter.ts:2212-2225: each enclosing scope's name joins outermost first, then the name, by `::`.
#[test]
fn enclosing_scopes_join_outermost_first() {
    let name = with_context("fn f() {}", &Config::default(), |ctx, root| {
        open_scope(ctx, "Outer", root);
        open_scope(ctx, "Inner", root);
        ctx.build_qualified_name("m")
    });
    assert_eq!(name, "Outer::Inner::m");
}

// tree-sitter.ts:2211: the enclosing C++ namespaces lead, before every stack scope.
#[test]
fn namespaces_lead_the_stack_scopes() {
    let name = with_context("fn f() {}", &Config::default(), |ctx, root| {
        ctx.namespace_prefix = vec!["a".into(), "b".into()];
        open_scope(ctx, "Outer", root);
        ctx.build_qualified_name("m")
    });
    assert_eq!(name, "a::b::Outer::m");
}

// tree-sitter.ts:2214-2219: an owner hung on a path replaces everything before it, namespaces included, and the
// scopes after it still append.
#[test]
fn an_object_path_owner_replaces_everything_before_it() {
    let name = with_context("fn f() {}", &Config::default(), |ctx, root| {
        ctx.namespace_prefix = vec!["ns".into()];
        open_scope(ctx, "Outer", root);
        let owner = open_scope(ctx, "App", root);
        ctx.object_path_owners.insert(owner, "window.App".into());
        open_scope(ctx, "Inner", root);
        ctx.build_qualified_name("m")
    });
    assert_eq!(name, "window.App::Inner::m");
}

// tree-sitter.ts:2220-2223: a stack id that names no created node adds no segment.
#[test]
fn a_stack_id_without_a_node_adds_nothing() {
    let name = with_context("fn f() {}", &Config::default(), |ctx, root| {
        open_scope(ctx, "Outer", root);
        ctx.push_scope("class:ghost".into());
        ctx.build_qualified_name("m")
    });
    assert_eq!(name, "Outer::m");
}
