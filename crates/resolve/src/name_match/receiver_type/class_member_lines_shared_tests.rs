// codechi:test rit
//! A class's member-declaration lines, remembered within a run.

use std::sync::Arc;

use super::class_member_lines_shared::class_member_lines_shared;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;
    use crate::driver::{next_run_id, RunScope};

    #[test]
    fn zit_class_member_lines_memo_is_scoped_to_a_run() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a/K.kt", "class K {\n val a: A // note\n}\n");
        let mut cls = node("k", NodeKind::Class, "K", "K", "a/K.kt", Language::Kotlin, 1);
        cls.end_line = 3;
        let mut previous: Option<Arc<[(String, u32)]>> = None;
        let mut ask = |same| {
            let got = class_member_lines_shared(&cls, &ctx);
            let texts: Vec<(&str, u32)> = got.iter().map(|(t, d)| (t.as_str(), *d)).collect();
            assert_eq!(texts, [("class K {", 0), (" val a: A ", 1), ("}", 1)]);
            assert_eq!(previous.as_ref().is_some_and(|p| Arc::ptr_eq(p, &got)), same);
            previous = Some(got);
        };
        {
            let _run = RunScope::enter(next_run_id());
            for same in [false, true] {
                ask(same);
            }
        }
        {
            let _run = RunScope::enter(next_run_id());
            ask(false);
        }
        for same in [false, false] {
            ask(same);
        }
    }
}
