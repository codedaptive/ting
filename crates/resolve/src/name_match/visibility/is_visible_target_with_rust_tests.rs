// codechi:test rit
use super::is_visible_target_with_rust::is_visible_target_with_rust;
use crate::driver::go::GoMemo;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_typed_mark_does_not_bypass_the_test_suite_gate() {
    let src = "fn f() { here(); }";
    let ctx = rust_project(&[
        ("src/app.rs", src),
        ("tests/check.rs", "pub fn helper() {}"),
    ]);
    let n = declared(&ctx, "tests/check.rs", "helper");
    let r = source_ref(
        src,
        "here()",
        "helper",
        "f",
        "src/app.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(!is_visible_target_with_rust(
        &n,
        &r,
        &ctx,
        &RustMemo::default(),
        &GoMemo::default()
    ));
}

// Fork name-matcher.ts:4279-4286: a Lua or Luau `local` belongs to its chunk.
#[test]
fn zut_a_lua_local_is_its_own_files() {
    for (language, text, from, expected) in [
        (Language::Lua, "local it = it", "spec/b_spec.lua", false),
        (Language::Luau, "local it = it", "spec/b_spec.lua", false),
        (Language::Lua, "it = it", "spec/b_spec.lua", true),
        (Language::Lua, "local it = it", "spec/helpers.lua", true),
    ] {
        let candidate = node("it", NodeKind::Variable, "it", "it", "spec/helpers.lua", language, 1);
        let mut ctx = context_of(vec![candidate.clone()]);
        ctx.add_file("spec/helpers.lua", text);
        let r = uref("caller", "it", EdgeKind::Calls.into(), from, language, 1);
        let visible = is_visible_target_with_rust(&candidate, &r, &ctx, &RustMemo::default(), &GoMemo::default());
        assert_eq!(visible, expected, "{language:?} {text:?} from {from}");
    }
}

mod integration {
    use super::*;
    use crate::driver::ReferenceResolver;
    use ::resolve_base::context::{MemoryContext, ResolutionContext};
    use ::resolve_base::types::{ResolvedBy, UnresolvedRef};

    const TEST_FILE: &str = "tests/unit/scaling_tests.rs";
    const TEST_SOURCE: &str = "use super::*;\n\nfn check() {\n    private_scale();\n}\n";

    fn project() -> MemoryContext {
        rust_project(&[
            ("Cargo.toml", "[package]\nname = \"app\"\n"),
            ("src/lib.rs", "mod scaling;\n"),
            (
                "src/scaling.rs",
                "fn private_scale() -> u32 { 2 }\npub fn scale() -> u32 { private_scale() }\n\
                 #[cfg(test)]\n#[path = \"../tests/unit/scaling_tests.rs\"]\nmod tests;\n",
            ),
            (TEST_FILE, TEST_SOURCE),
            ("tests/unit/other_tests.rs", TEST_SOURCE),
        ])
    }

    fn call(ctx: &MemoryContext, file: &str) -> UnresolvedRef {
        source_ref(
            TEST_SOURCE,
            "private_scale()",
            "private_scale",
            &declared(ctx, file, "check").id,
            file,
            ReferenceKind::Edge(EdgeKind::Calls),
        )
    }

    // Fork 4fdda779 name-matcher.ts:4252-4260, :4259, :3036-3052.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_claimed_test_file_sees_private_parent_item() {
        let ctx = project();
        let candidate = declared(&ctx, "src/scaling.rs", "private_scale");
        let r = call(&ctx, TEST_FILE);
        assert!(is_visible_target_with_rust(
            &candidate, &r, &ctx, &RustMemo::default(), &GoMemo::default()
        ));
    }

    // Fork 4fdda779 name-matcher.ts:4252-4260, :4259, :3036-3052.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_unclaimed_test_file_cannot_see_private_item() {
        let ctx = project();
        let candidate = declared(&ctx, "src/scaling.rs", "private_scale");
        let r = call(&ctx, "tests/unit/other_tests.rs");
        assert!(!is_visible_target_with_rust(
            &candidate, &r, &ctx, &RustMemo::default(), &GoMemo::default()
        ));
    }

    // Fork 4fdda779 name-matcher.ts:4252-4260, :4259, :3036-3052.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_claimed_test_bare_call_resolves_to_private_parent_item() {
        let ctx = project();
        let r = call(&ctx, TEST_FILE);
        let found = ReferenceResolver::new(&ctx).resolve_one(&r);
        let answer = found.and_then(|m| {
            ctx.get_node_by_id(&m.target_node_id)
                .map(|n| (n.file_path, n.name, m.resolved_by))
        });
        assert_eq!(
            answer,
            Some(("src/scaling.rs".into(), "private_scale".into(), ResolvedBy::ExactMatch))
        );
    }
}
