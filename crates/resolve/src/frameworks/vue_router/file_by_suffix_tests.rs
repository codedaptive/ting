// codechi:test rit
use super::file_by_suffix::file_by_suffix;
use ::resolve_base::context::MemoryContext;

// Fork vue-router.ts:383-399.
#[test]
fn zut_suffix_resolves_one_index_file() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("apps/a/src/views/login/index.vue", "");
    ctx.add_file("apps/a/src/views/other/index.vue", "");
    assert_eq!(file_by_suffix("@/views/login/index", "apps/a/src/router/index.ts", &ctx).as_deref(), Some("apps/a/src/views/login/index.vue"));
}

#[test]
fn zut_suffix_matching_two_files_is_ambiguous() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("apps/a/src/views/login/index.vue", "");
    ctx.add_file("apps/a/other/views/login/index.vue", "");
    assert_eq!(file_by_suffix("@/views/login/index", "apps/a/src/router/index.ts", &ctx), None);
}
