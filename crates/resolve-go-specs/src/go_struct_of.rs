//! `go_struct_of`: the struct a named Go type is.

use std::rc::Rc;

use resolve_base_model::context::ResolutionContext;
use shared_model::NodeKind;

use resolve_go_syntax::go_normalize_type;
use resolve_go_types::{GoTypeText, go_named_type_decls};
use resolve_go_memo::GoMemo;
use crate::go_struct_members_of::go_struct_members_of;
use crate::go_type_spec_of::go_type_spec_of;
use resolve_go_memo::GoStructMembers;
use crate::go_value_depth::GO_VALUE_DEPTH;

/// The struct the named Go type `t` is (a pointer's, the type pointed to's), with the file that declares it: its own
/// declaration, or the struct an alias or a defined type (`type B A`) names (fork `goStructOf`,
/// `src/resolution/name-matcher.ts:27546-27567`). `Some(None)` for a type from outside the project; `None` when it
/// can't be told or is no struct.
pub fn go_struct_of(
    t: &GoTypeText,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
    depth: u32,
) -> Option<Option<(Rc<GoStructMembers>, String)>> {
    if depth > GO_VALUE_DEPTH {
        return None;
    }
    let text = t.text.strip_prefix('*').unwrap_or(&t.text).to_string();
    let Some((_, nodes)) = go_named_type_decls(&GoTypeText { text, ..t.clone() }, ctx, go)? else {
        return Some(None);
    };
    for n in &nodes {
        match n.kind {
            NodeKind::Struct => {
                if let Some(members) = go_struct_members_of(n, ctx, go) {
                    return Some(Some((members, n.file_path.clone())));
                }
            }
            NodeKind::TypeAlias => {
                let Some(spec) = go_type_spec_of(n, ctx, go) else { continue };
                let named = GoTypeText {
                    text: go_normalize_type(&spec.underlying),
                    file: n.file_path.clone(),
                    params: Some(Rc::clone(&spec.params)),
                };
                let via = go_struct_of(&named, ctx, go, depth + 1);
                if via.is_some() {
                    return via;
                }
            }
            _ => {}
        }
    }
    None
}
