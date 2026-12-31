// codechi:test rit
//! Browser global names, fork name-matcher.ts:4369-4372 and js-builtins.ts:17-20.

use super::is_browser_host_global::is_browser_host_global;
use ::resolve_base::{context::MemoryContext, types::UnresolvedRef};
use ::shared::{EdgeKind, Language};

fn check(name: &str, language: Language, source: &str) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.js", source);
    let r = UnresolvedRef {
        from_node_id: "caller".into(), reference_name: "m".into(), reference_kind: EdgeKind::Calls.into(),
        line: 1, column: 0, file_path: "a.js".into(), language, candidates: None, row_id: None, name_tail: None,
    };
    is_browser_host_global(name, &r, &ctx)
}

#[test]
fn zut_non_js_not_global() { assert!(!check("self", Language::Swift, "self.m()")); }
#[test]
fn zut_unknown_name_not_global() { assert!(!check("service", Language::Javascript, "service.m()")); }

mod integration {
    use super::*;

    #[test]
    fn zit_all_browser_host_names() {
        for name in ["window", "self", "globalThis", "document", "localStorage", "sessionStorage", "location", "history", "navigator", "screen", "performance"] {
            assert!(check(name, Language::Javascript, ""), "{name}");
        }
    }

    #[test]
    fn zit_typescript_browser_global() { assert!(check("self", Language::Typescript, "self.m()")); }

    #[test]
    fn zit_bound_name_not_global() { assert!(!check("self", Language::Javascript, "var self = this; self.m()")); }
}
