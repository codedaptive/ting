//! `swift_decl_of`: what the project declares a Swift type as.

use std::cell::RefCell;

use crate::is_swift_owner_kind::is_swift_owner_kind;
use crate::swift_head_of::swift_head_of;
use crate::swift_std_supers::swift_std_supers;
use resolve_run_scope::{RunLruMemo, remembered_in_run};
use resolve_objc_members::objc_system_super;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node};

/// Answers one thread keeps for a run. Each is a type name and its few supertypes; a project names
/// a few thousand types at most, and an evicted answer costs one walk of the type's declarations'
/// heads.
const KEEP: usize = 4096;

/// What the project declares a Swift type as (fork `swiftDeclOf`): the supertypes and protocols
/// every declaration and extension of it names (after the standard library's own,
/// `swift_std_supers`, or else the UIKit / AppKit superclass), and whether any of them is the type
/// itself rather than an extension of an outside one (`extension Sequence`).
///
/// Within a resolver run each thread remembers the last `KEEP` answers, keyed by `type_name`
/// (`remembered_in_run`), as the fork keeps one map per context (`SWIFT_DECLS`,
/// name-matcher.ts:7415-7440), cleared in `clearNameMatcherMemos`; the `KEEP` bound is the port's.
/// The declarations' heads come from file text read in the same run, and the memo starts empty at
/// each run, so an answer holds only what this run read. Outside a run nothing is remembered.
pub fn swift_decl_of(type_name: &str, ctx: &dyn ResolutionContext) -> (Vec<String>, bool) {
    thread_local! {
        static ANSWERS: RefCell<RunLruMemo<(Vec<String>, bool)>> =
            RefCell::new(RunLruMemo::new(KEEP));
    }
    let decls = ctx.shared_nodes_by_name(type_name);
    remembered_in_run(&ANSWERS, type_name, || decl_of(type_name, &decls, ctx))
}

/// `swift_decl_of`'s answer, read afresh from `decls`, the nodes named `type_name`.
fn decl_of(type_name: &str, decls: &[Node], ctx: &dyn ResolutionContext) -> (Vec<String>, bool) {
    let mut supers: Vec<String> = match swift_std_supers(type_name) {
        Some(std) => std.iter().map(|s| s.to_string()).collect(),
        None => objc_system_super(type_name)
            .map(String::from)
            .into_iter()
            .collect(),
    };
    let mut project_type = false;
    for decl in decls {
        if decl.language != Language::Swift || !is_swift_owner_kind(decl.kind) {
            continue;
        }
        let (head, extension) = swift_head_of(decl, ctx);
        supers.extend(head);
        project_type |= !extension;
    }
    (supers, project_type)
}
