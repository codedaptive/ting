//! `type_of_member`: the class a Pascal member's value has.

use std::sync::OnceLock;

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use regex::Regex;

use resolve_pascal_units::class_named;
use crate::declared_type_text::declared_type_text;
use resolve_pascal_outline::{PascalMemo, is_routine};
use crate::routine_result_type::routine_result_type;

fn type_name_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[A-Za-z_][\w.]*").expect("literal regex"))
}

/// The class a routine's result names (see `routine_result_type`), or the one the dotted name a field's,
/// variable's or property's declared type starts with names (see `declared_type_text`), seen from the member's
/// file (the fork's `typeOfMember`, pascal-scope.ts:1071-1084). `None` when it names no class the project declares.
pub fn type_of_member(member: &Node, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Option<Node> {
    let hit = memo.member_types.borrow().get(&member.id).cloned();
    if let Some(hit) = hit {
        return hit;
    }
    let type_name = if is_routine(member) {
        routine_result_type(member)
    } else {
        type_name_re().find(&declared_type_text(member, ctx)).map(|m| m.as_str().to_string())
    };
    let found = type_name.and_then(|name| class_named(&name, &member.file_path, 0, ctx, memo));
    memo.member_types.borrow_mut().insert(member.id.clone(), found.clone());
    found
}
