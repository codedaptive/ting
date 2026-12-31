// codechi:test rit
use super::{resolve_sveltekit_navigation::resolve_sveltekit_navigation, test_support::project, SveltekitRouterFramework};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

const LOADER: &str = "src/routes/+page.server.js";

fn call(name: &str, line: u32, language: Language) -> UnresolvedRef {
    let mut r = uref("loader", name, ReferenceKind::Edge(EdgeKind::Calls), LOADER, language, line);
    r.column = 0;
    r
}

fn target(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<String> {
    resolve_sveltekit_navigation(r, ctx, &SveltekitRouterFramework::default()).map(|resolved| resolved.target_node_id)
}

// Fork frameworks/sveltekit-router.ts:149.
#[test]
fn zut_call_in_another_language_does_not_resolve() {
    let ctx = project("goto('/a')");
    assert_eq!(target(&ctx, &call("goto", 1, Language::Python)), None);
}

// Fork frameworks/sveltekit-router.ts:158: only `goto` follows a local; `redirect`'s destination must be literal.
#[test]
fn zut_redirect_does_not_follow_a_local() {
    let ctx = project("const href = '/a'\nredirect(303, href)");
    assert_eq!(target(&ctx, &call("redirect", 2, Language::Javascript)), None);
}

// Fork frameworks/sveltekit-router.ts:159-161: the local is looked for from the enclosing node's first line only.
#[test]
fn zut_local_above_the_enclosing_node_is_not_followed() {
    let mut ctx = project("const href = '/a'\nfunction go() {\n  goto(href)\n}");
    ctx.add_node(node("loader", NodeKind::Function, "go", "go", LOADER, Language::Javascript, 2));
    assert_eq!(target(&ctx, &call("goto", 3, Language::Javascript)), None);
}

// Fork frameworks/sveltekit-router.ts:150-151: a file in an app with no pages has nothing to navigate to.
#[test]
fn zut_project_without_pages_does_not_resolve() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(LOADER, "goto('/a')");
    assert_eq!(target(&ctx, &call("goto", 1, Language::Javascript)), None);
}

// Fork frameworks/sveltekit-router.ts:155-156; Rust columns are byte offsets, and non-ASCII text never panics.
#[test]
fn zut_non_ascii_before_the_call_resolves() {
    let ctx = project("const é = 1; goto('/a')");
    let mut r = call("goto", 1, Language::Javascript);
    r.column = 14;
    assert_eq!(target(&ctx, &r).as_deref(), Some("route:src/routes/a/+page.svelte:/a:1"));
}
