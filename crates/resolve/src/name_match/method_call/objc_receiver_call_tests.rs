// codechi:test rit
//! An Objective-C message on a typed receiver, through the receiver readers and the method lookup it calls (fork
//! `matchMethodCall`, name-matcher.ts:24588-24591,24631-24635,24834-24842,24896).

use super::objc_receiver_call::objc_receiver_call;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

fn add(ctx: &mut MemoryContext, kind: NodeKind, qualified: &str, file: &str, start: u32, end: u32) {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    let mut n = node(qualified, kind, name, qualified, file, Language::Objc, start);
    n.end_line = end;
    ctx.add_node(n);
}

const LIST_H: &str = "@interface List : OFObject\n- (id)next;\n@end\n";
const READER_M: &str = "@implementation Reader\n{\n\tList *_items;\n\tNSMapTable *_table;\n\tOther *_other;\n}\n- (void)read\n{\n\tList *local = nil;\n\t[local next];\n\t[_items next];\n\t[_table next];\n\t[_other next];\n\t[_unknown next];\n}\n@end\n";

fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("List.h", LIST_H);
    ctx.add_file("Reader.m", READER_M);
    add(&mut ctx, NodeKind::Class, "List", "List.h", 1, 3);
    add(&mut ctx, NodeKind::Method, "List::next", "List.h", 2, 2);
    add(&mut ctx, NodeKind::Class, "Other", "Other.h", 1, 3);
    add(&mut ctx, NodeKind::Class, "Reader", "Reader.m", 1, 16);
    add(&mut ctx, NodeKind::Method, "Reader::read", "Reader.m", 7, 15);
    ctx
}

fn call(receiver: &str, line: u32) -> Option<Option<(String, ResolvedBy, f64)>> {
    let ctx = project();
    let r = uref("Reader::read", &format!("{receiver}.next"), EdgeKind::Calls.into(), "Reader.m", Language::Objc, line);
    objc_receiver_call(receiver, "next", &r, &ctx, &SwiftMemo::default())
        .map(|found| found.map(|m| (m.target_node_id, m.resolved_by, m.confidence)))
}

mod integration {
    use super::*;

    #[test]
    fn zit_a_local_or_an_ivar_of_a_project_class_gives_its_method() {
        let expected = Some(Some(("List::next".to_string(), ResolvedBy::InstanceMethod, 0.9)));
        assert_eq!(call("local", 10), expected);
        assert_eq!(call("_items", 11), expected);
    }

    #[test]
    fn zit_an_outside_class_decides_no_edge() {
        assert_eq!(call("_table", 12), Some(None));
    }

    #[test]
    fn zit_a_project_class_without_the_method_or_an_unread_receiver_stays_open() {
        assert_eq!(call("_other", 13), None);
        assert_eq!(call("_unknown", 14), None);
    }
}
