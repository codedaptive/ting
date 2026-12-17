//! Regression tests of `match_reference`'s self-inheritance branch: a selected caller that names a supertype of its own
//! name gets the other type of that name the fork's `otherSupertypeNamed` picks (name-matcher.ts 29354). Driven through
//! the public `match_reference` only.

use ::resolve_context_memory::MemoryContext;
use ::resolve_base_resolver::JsImportResolver;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use resolve_go_memo::GoMemo;
use resolve_driver::match_reference;
use resolve_name_memo::ExactNameMemo;
use resolve_scope_data::RustMemo;
use resolve_type_memo::SwiftMemo;

const HEADER: &str = "@protocol SDDiskCache <NSObject>\n@end\n@interface SDDiskCache : NSObject <SDDiskCache>\n@end\n@interface SDDiskCache ()\n@end\n";

fn conforms(from: &str, file: &str, line: u32) -> UnresolvedRef {
    let mut r = uref(
        from,
        "SDDiskCache",
        EdgeKind::Implements.into(),
        file,
        Language::Objc,
        line,
    );
    r.column = 35;
    r
}

fn answer(r: &UnresolvedRef, files: &[(&str, &str)], nodes: Vec<Node>) -> Option<ResolvedRef> {
    let mut ctx = MemoryContext::default();
    for (path, content) in files {
        ctx.add_file(path, content);
    }
    for n in nodes {
        ctx.add_node(n);
    }
    match_reference(r, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
}

#[test]
fn self_inheritance_prefers_the_protocol_over_the_class_in_the_same_header() {
    let protocol = node(
        "protocol:Sources/SDDiskCache.h:SDDiskCache:1",
        NodeKind::Protocol,
        "SDDiskCache",
        "SDDiskCache",
        "Sources/SDDiskCache.h",
        Language::Objc,
        1,
    );
    let class = node(
        "class:Sources/SDDiskCache.h:SDDiskCache:3",
        NodeKind::Class,
        "SDDiskCache",
        "SDDiskCache",
        "Sources/SDDiskCache.h",
        Language::Objc,
        3,
    );
    let extension = node(
        "class:Sources/SDDiskCache.h:SDDiskCache:5",
        NodeKind::Class,
        "SDDiskCache",
        "SDDiskCache",
        "Sources/SDDiskCache.h",
        Language::Objc,
        5,
    );
    let r = conforms(&class.id, "Sources/SDDiskCache.h", 3);
    let got = answer(
        &r,
        &[("Sources/SDDiskCache.h", HEADER)],
        vec![protocol.clone(), class, extension],
    );
    assert_eq!(got.map(|m| m.target_node_id), Some(protocol.id));
}

#[test]
fn an_ordinary_match_is_not_replaced_by_the_fallback() {
    let caller = node(
        "function:a/Use.scala:run:2",
        NodeKind::Function,
        "run",
        "a/Use.scala::run",
        "a/Use.scala",
        Language::Scala,
        2,
    );
    let helper = node(
        "class:b/Helper.scala:Helper:1",
        NodeKind::Class,
        "Helper",
        "Helper",
        "b/Helper.scala",
        Language::Scala,
        1,
    );
    let r = uref(
        &caller.id,
        "Helper",
        EdgeKind::Calls.into(),
        "a/Use.scala",
        Language::Scala,
        2,
    );
    let got = answer(
        &r,
        &[
            ("a/Use.scala", "def run() = Helper()\n"),
            ("b/Helper.scala", "class Helper\n"),
        ],
        vec![caller, helper.clone()],
    );
    assert_eq!(got.map(|m| m.target_node_id), Some(helper.id));
}
