// codechi:test rit
use super::is_rust_generic_param::is_rust_generic_param;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

#[test]
fn a_name_inside_a_generics_list_but_not_one_outside_it() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("a.rs", "impl<'de, E> Visitor<'de> for V<E> {\n    fn visit<W: Write>(w: W) -> Result<E::Value, Pin<File>> {}\n}\n");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let r = |name: &str| uref("f", name, ReferenceKind::Edge(EdgeKind::References), "a.rs", Language::Rust, 2);
    assert!(is_rust_generic_param("E", &r("E"), cx));
    assert!(is_rust_generic_param("W", &r("W"), cx));
    assert!(!is_rust_generic_param("Visitor", &r("Visitor"), cx));
    assert!(!is_rust_generic_param("value", &r("value"), cx));
}

mod integration {
    use super::*;

    #[test]
    fn zit_generic_names_are_distinct_and_respect_unicode_word_boundaries_across_lines() {
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("a.rs", "fn run<\n FooBar, éFoo: Bound, Alpha, Beta: Bound\n>() {}\n");
        let memo = RustMemo::default();
        let cx = RustCx { ctx: &ctx, memo: &memo };
        let r = uref("f", "Alpha", ReferenceKind::Edge(EdgeKind::References), "a.rs", Language::Rust, 3);
        assert!(!is_rust_generic_param("Foo", &r, cx));
        assert!(is_rust_generic_param("Alpha", &r, cx));
        assert!(is_rust_generic_param("Beta", &r, cx));
        assert!(!is_rust_generic_param("Gamma", &r, cx));
    }
}
