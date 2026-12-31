// codechi:test rit
//! What a type parameter is bounded by.

use super::type_parameter_bound_in::type_parameter_bound_in;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn decl(ctx: &mut MemoryContext, file: &str, text: &str) -> Node {
    ctx.add_file(file, text);
    node(file, NodeKind::Class, "A", "A", file, Language::Swift, 1)
}

mod integration {
    use super::*;

    #[test]
    fn zit_a_named_bound_in_any_of_the_spellings() {
        let mut ctx = MemoryContext::default();
        let a = decl(&mut ctx, "a.swift", "struct A<T: Proto.Base, U> {");
        let b = decl(&mut ctx, "b.java", "class A<T extends Exc & Ser> {");
        let c = decl(&mut ctx, "c.cs", "class A<T> where T : Ctx {");
        assert_eq!(
            type_parameter_bound_in("T", &[a], &ctx),
            Some(Some("Base".into()))
        );
        assert_eq!(
            type_parameter_bound_in("T", &[b], &ctx),
            Some(Some("Exc".into()))
        );
        assert_eq!(
            type_parameter_bound_in("T", &[c], &ctx),
            Some(Some("Ctx".into()))
        );
    }

    #[test]
    fn zit_pin_regex_once_bounds_track_each_parameter_name() {
        let mut ctx = MemoryContext::default();
        let a = decl(&mut ctx, "pins.cs", "class A<TT: Wrong, T: First, U: Second, V> {");
        assert_eq!(type_parameter_bound_in("T", &[a.clone()], &ctx), Some(Some("First".into())));
        assert_eq!(type_parameter_bound_in("U", &[a.clone()], &ctx), Some(Some("Second".into())));
        assert_eq!(type_parameter_bound_in("V", &[a], &ctx), Some(None));
    }

    #[test]
    fn zit_pin_regex_once_where_uses_ascii_word_boundary() {
        let mut ctx = MemoryContext::default();
        let a = decl(&mut ctx, "pins.cs", "class A<T> éwhere T : Bound {");
        assert_eq!(type_parameter_bound_in("T", &[a], &ctx), Some(Some("Bound".into())));
    }

    #[test]
    fn zit_a_parameter_without_a_bound_and_a_name_that_is_none() {
        let mut ctx = MemoryContext::default();
        let a = decl(&mut ctx, "a.swift", "struct A<T: Proto, U> {");
        assert_eq!(type_parameter_bound_in("U", &[a.clone()], &ctx), Some(None));
        assert_eq!(type_parameter_bound_in("V", &[a.clone()], &ctx), None);
        assert_eq!(type_parameter_bound_in("lower", &[a], &ctx), None);
    }
}
