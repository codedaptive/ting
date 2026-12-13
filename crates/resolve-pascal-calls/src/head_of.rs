//! `head_of`: what a dotted Pascal name's first link is.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

use resolve_pascal_units::{class_named, own_unit_declaration, unit_declaration, unit_file_named, used_unit_files};
use resolve_pascal_routines::is_class_kind;
use resolve_pascal_types::{member_in_hierarchy, type_of_member};
use crate::path_head::PathHead;
use resolve_pascal_outline::PascalMemo;

/// The first link `name` of a dotted name used in a routine of class `cls` (the fork's `headOf`,
/// pascal-scope.ts:573-591): `:TFoo`, a local's declared type, is a value of that class; `Self` a value of `cls`;
/// a member of the class's hierarchy, a value of its type (see `type_of_member`); a declaration of the unit or of a
/// used unit, last first, the class itself when it is one and a value of its type otherwise; else the unit of that
/// name. A value whose class the project does not declare has no type. `None` when the name is none of these, and
/// for `Self` in a free routine.
pub fn head_of(
    name: &str,
    cls: Option<&Node>,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &PascalMemo,
) -> Option<PathHead> {
    if let Some(type_name) = name.strip_prefix(':') {
        return Some(value(class_named(type_name, &r.file_path, 0, ctx, memo)));
    }
    let lower = name.to_lowercase();
    if lower == "self" {
        return cls.map(|c| value(Some(c.clone())));
    }
    if let Some(member) = cls.and_then(|c| member_in_hierarchy(c, &lower, ctx, memo)) {
        return Some(value(type_of_member(&member, ctx, memo)));
    }
    let decl = own_unit_declaration(&r.file_path, &lower, ctx, memo).or_else(|| {
        used_unit_files(&r.file_path, ctx, memo)
            .iter()
            .rev()
            .find_map(|file| unit_declaration(file, &lower, &r.file_path, ctx, memo))
    });
    if let Some(decl) = decl {
        if is_class_kind(decl.kind) {
            return Some(PathHead { type_node: Some(decl), class_ref: true, unit_file: None });
        }
        return Some(value(type_of_member(&decl, ctx, memo)));
    }
    unit_file_named(&lower, &r.file_path, ctx, memo).map(|file| PathHead {
        type_node: None,
        class_ref: false,
        unit_file: Some(file),
    })
}

/// A value of `type_node`.
fn value(type_node: Option<Node>) -> PathHead {
    PathHead { type_node, class_ref: false, unit_file: None }
}
