//! `objc_call_shape`: read how a bare Objective-C name is written at its site.

use std::sync::OnceLock;

use regex::Regex;

use crate::objc_shape::ObjcShape;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::ReferenceKind;

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The byte offsets where `name` stands alone in `line`: no word character or `.` before it, no word character after.
fn occurrences<'a>(line: &'a str, name: &'a str) -> impl Iterator<Item = usize> + 'a {
    line.match_indices(name)
        .map(|(at, _)| at)
        .filter(move |&at| {
            let before = line[..at].chars().next_back();
            let after = line[at + name.len()..].chars().next();
            !before.is_some_and(|c| is_word(c) || c == '.') && !after.is_some_and(is_word)
        })
}

/// A bare Objective-C call reference's shape at its site (fork `objcCallShape`): read from the reference's line, the
/// first occurrence of the selector's first part decides. `[super m]` is a super send and `[self m]` or
/// `[[self class] m]` a self send, at once; `m(` outside a message is C call syntax unless a later occurrence is a
/// send. `None` for any other site, any other reference, or an unreadable line.
pub fn objc_call_shape(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ObjcShape> {
    static SELECTOR: OnceLock<Regex> = OnceLock::new();
    static IN_MESSAGE: OnceLock<Regex> = OnceLock::new();
    static TO_SUPER: OnceLock<Regex> = OnceLock::new();
    static TO_SELF: OnceLock<Regex> = OnceLock::new();
    let selector = SELECTOR.get_or_init(|| {
        Regex::new(r"^[A-Za-z_]\w*:*(?:\w+:)*$").expect("the selector pattern is a valid regex")
    });
    let in_message = IN_MESSAGE.get_or_init(|| {
        Regex::new(r"\[\s*[\w.]+\s+$").expect("the receiver pattern is a valid regex")
    });
    let to_super = TO_SUPER
        .get_or_init(|| Regex::new(r"\[\s*super\s+$").expect("the super pattern is a valid regex"));
    let to_self = TO_SELF.get_or_init(|| {
        Regex::new(r"\[\s*(?:self|\[\s*self\s+class\s*\])\s+$")
            .expect("the self pattern is a valid regex")
    });
    if r.language != Language::Objc
        || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls)
        || !selector.is_match(&r.reference_name)
    {
        return None;
    }
    let text = ctx.read_file(&r.file_path)?;
    let line = text.split('\n').nth((r.line as usize).checked_sub(1)?)?;
    let line = line.strip_suffix('\r').unwrap_or(line);
    let name = r
        .reference_name
        .split(':')
        .next()
        .filter(|n| !n.is_empty())?;
    let mut shape = None;
    for at in occurrences(line, name) {
        let (before, after) = (&line[..at], &line[at + name.len()..]);
        if after.trim_start().starts_with('(') && !in_message.is_match(before) {
            shape = shape.or(Some(ObjcShape::CCall));
        } else if to_super.is_match(before) {
            return Some(ObjcShape::SuperSend);
        } else if to_self.is_match(before) {
            return Some(ObjcShape::SelfSend);
        }
    }
    shape
}
