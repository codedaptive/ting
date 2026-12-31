// codechi:test zit
use super::test_support::*;

// Oracle corrected to the pin (f2b04c92 src/extraction/tree-sitter.ts:2240-2242): walkInitializer always calls
// visitFunctionBody, with no walked-once guard, so each explicit walk records its calls again. The once-only
// expectation `["target"]` is in git history.
#[test]
fn recovery_u3_a_hook_walked_initializer_is_visited_on_each_explicit_walk() {
    with_context("fn f() { target(); }", &Config::default(), |ctx, root| {
        let body = root
            .named_child(0)
            .unwrap()
            .child_by_field_name("body")
            .unwrap();
        ctx.walk_initializer(body, "");
        ctx.walk_initializer(body, "");
        assert_eq!(
            refs(&ctx.result, "file:src/test.rs"),
            ["target", "target"]
        );
    });
}
