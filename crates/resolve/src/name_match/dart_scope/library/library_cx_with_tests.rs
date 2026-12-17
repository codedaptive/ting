// codechi:test rit
//! `LibraryCx::with`: the model's memos live in the resolver's `ExactNameMemo` until it is cleared.

use super::directives_of::directives_of;
use super::library_cx::LibraryCx;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

#[test]
fn dart_answers_are_kept_until_the_memo_is_cleared() {
    let memo = ExactNameMemo::default();
    let parts = |ctx: &MemoryContext| LibraryCx::with(ctx, &memo, |cx| directives_of("lib/a.dart", cx).map(|d| d.parts.len()));
    let mut ctx = MemoryContext::default();
    ctx.add_file("lib/a.dart", "part 'b.dart';\n");
    assert_eq!(parts(&ctx), Some(1));
    ctx.add_file("lib/a.dart", "");
    assert_eq!(parts(&ctx), Some(1));
    memo.clear();
    assert_eq!(parts(&ctx), Some(0));
}
