//! `is_object_member_reachable_by_name`: whether a reference by name alone can mean an object literal's member (fork
//! name-matcher.ts:15860).

use crate::destructures_member::destructures_member;
use crate::holder_path::holder_path;
use crate::object_literal_owner_of::object_literal_owner_of;
use crate::this_object_of::this_object_of;
use resolve_written_receiver::bare_call_receiver;
use ::resolve_base::cached_regex::cached_regex;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::object_literal::line_at;
use ::resolve_base::source_text::is_js_word_char;
use ::resolve_base::source_text::rust_byte_column;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;

/// Whether (line, column) falls inside `n`'s source range, its end column excluded (fork `positionWithin`,
/// name-matcher.ts:15797-15802).
fn position_within(line: u32, column: u32, n: &Node) -> bool {
    if line < n.start_line || line > n.end_line {
        return false;
    }
    if line == n.start_line && column < n.start_column {
        return false;
    }
    !(line == n.end_line && column >= n.end_column)
}

/// Whether `n`'s first line, from its start column, is a function expression named `n`'s own name
/// (`load: function load() { load() }`), so a call to that name inside it is the function calling itself (fork
/// name-matcher.ts:15873-15876). The fork's `(?![\w$])` after the name is checked by hand.
fn names_itself(n: &Node, ctx: &dyn ResolutionContext) -> bool {
    let Some(lines) = ctx.read_lines(&n.file_path) else {
        return false;
    };
    let line = line_at(&lines, n.start_line);
    let text = &line[rust_byte_column(line, n.start_column)..];
    let Some(head) = cached_regex(&format!(r"^(?:async\s+)?function\s*\*?\s*{}", regex::escape(&n.name))) else {
        return false;
    };
    head.find(text).is_some_and(|m| !text[m.end()..].starts_with(is_js_word_char))
}

/// Whether a reference by name alone can mean the function `n` (fork `isObjectMemberReachableByName`,
/// name-matcher.ts:15860-15878). A function that is no object literal's direct member always can. A member is named
/// bare only three ways: the owner's own `this.load()` written in the literal, inside one of the object's own methods
/// (not an arrow member); a named function expression calling itself; and a binding the reference's file destructures
/// off the owner's path (`const { load } = App`). A bare `load()`, a callback `setTimeout(load)`, or
/// `window.Other.load()` never means the member.
pub fn is_object_member_reachable_by_name(n: &Node, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    let Some(owner) = object_literal_owner_of(n, ctx) else {
        return true;
    };
    if r.file_path == n.file_path {
        let on_this = position_within(r.line, r.column, &owner)
            && bare_call_receiver(r, ctx).is_some_and(|written| written.receiver == "self");
        if on_this
            && ctx
                .get_node_by_id(&r.from_node_id)
                .and_then(|caller| this_object_of(&caller, ctx))
                .is_some_and(|object| object.id == owner.id)
        {
            return true;
        }
        if position_within(r.line, r.column, n) && names_itself(n, ctx) {
            return true;
        }
    }
    destructures_member(&r.file_path, &holder_path(&owner), &n.name, ctx)
}
