// codechi:test rit
//! Global self head, fork name-matcher.ts:4409-4411.

use super::is_js_global_self::is_js_global_self;
use ::resolve_base::{context::MemoryContext, types::UnresolvedRef};
use ::shared::{EdgeKind, Language};

fn check(head: &str, language: Language, source: &str) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.js", source);
    let r = UnresolvedRef {
        from_node_id: "caller".into(), reference_name: "m".into(), reference_kind: EdgeKind::Calls.into(),
        line: 1, column: 0, file_path: "a.js".into(), language, candidates: None, row_id: None, name_tail: None,
    };
    is_js_global_self(head, &r, &ctx)
}

#[test]
fn zut_property_self_is_not_global_head() { assert!(!check("x.self", Language::Javascript, "self.m()")); }
#[test]
fn zut_identifier_ending_in_self_is_not_global_head() { assert!(!check("myself", Language::Javascript, "self.m()")); }
#[test]
fn zut_swift_self_is_not_javascript_global() { assert!(!check("self", Language::Swift, "self.m()")); }

mod integration {
    use super::*;

    #[test]
    fn zit_self_head_is_global() { assert!(check("self", Language::Javascript, "self.m()")); }
    #[test]
    fn zit_non_identifier_prefix_is_accepted() { assert!(check("(self", Language::Typescript, "self.m()")); }
    #[test]
    fn zit_bound_self_is_not_global() { assert!(!check("self", Language::Javascript, "var self = this; self.m()")); }
}
