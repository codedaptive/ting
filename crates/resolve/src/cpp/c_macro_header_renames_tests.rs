// codechi:test rit
//! `c_macro_header_renames`: the fork's header pass (c-macro-renames.ts:58-73) reads headers only.

use std::collections::BTreeSet;

use super::c_macro_header_renames::c_macro_header_renames;
use ::resolve_base::context::MemoryContext;

#[test]
fn zut_every_header_is_read_and_no_source_file() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("sdscompat.h", "#define sds hisds\n");
    ctx.add_file("inc/b.HPP", "#define T Real\n");
    ctx.add_file("a.c", "#define U V\n");
    let names: BTreeSet<String> = c_macro_header_renames(&ctx).into_keys().collect();
    assert_eq!(names, BTreeSet::from(["T", "sds"].map(String::from)));
}
