// codechi:test rit
use super::go_unread_file_methods;
use crate::driver::go::GoMemo;
use ::resolve_base::context::MemoryContext;
use std::collections::HashSet;

#[test]
fn reads_each_receiver_method_from_the_text() {
    // Fork name-matcher.ts:27077-27100.
    let mut ctx = MemoryContext::default();
    let text = "func (x *T) A() {}\nfunc (T) B() {}\nfunc (l *List[K]) C[V any]() {}\n  func (y T) D() {}\nfunc F() {}\n";
    ctx.add_disk_file("gen/gen.go", text);
    let go = GoMemo::default();
    let want: HashSet<String> = ["T::A", "T::B", "List::C"].map(String::from).into();
    assert_eq!(go_unread_file_methods("gen/gen.go", &ctx, &go).as_deref(), Some(&want));
    assert_eq!(go_unread_file_methods("gen/missing.go", &ctx, &go), None);
}
