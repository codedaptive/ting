//! The members of a Python class with a given name.

use std::collections::HashSet;

use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use ::strip_comments::strip_comments::strip_comments_for_regex;
use ::strip_comments::strip_comments::CommentLang;

use crate::python_bases::python_bases;

/// Classes visited per lookup before giving up, the fork's bound on deep or cyclic hierarchies.
const MAX_CLASSES: usize = 16;

/// What `member` names on the Python class `cls` (fork `pythonMembers`, name-matcher.ts:502-511). A line of the
/// class body, comments and docstrings blanked, that assigns or annotates it (`x = …`, `x: …`, `self.x = …`,
/// `cls.x: …`) gives `[cls]`: an instance or class attribute shadows any method of that name, and the class itself is
/// no function for a caller to take. The pattern is the fork's, so `self.x == y` on a line of its own counts too.
/// Otherwise the class's own nodes qualified `<cls>::<member>` in its file; otherwise the union of what each base
/// gives, in base order, each node once. A class already visited, or a 17th, gives nothing.
pub fn python_members(cls: &Node, member: &str, ctx: &dyn ResolutionContext) -> Vec<Node> {
    members_of(cls, member, ctx, &mut HashSet::new())
}

fn members_of(cls: &Node, member: &str, ctx: &dyn ResolutionContext, seen: &mut HashSet<String>) -> Vec<Node> {
    if seen.len() >= MAX_CLASSES || !seen.insert(cls.id.clone()) {
        return Vec::new();
    }
    if assigns_in_body(cls, member, ctx) {
        return vec![cls.clone()];
    }
    let own: Vec<Node> = ctx
        .get_nodes_by_qualified_name(&format!("{}::{member}", cls.qualified_name))
        .into_iter()
        .filter(|n| n.file_path == cls.file_path)
        .collect();
    if !own.is_empty() {
        return own;
    }
    let mut ids = HashSet::new();
    python_bases(cls, ctx)
        .iter()
        .flat_map(|base| members_of(base, member, ctx, seen))
        .filter(|n| ids.insert(n.id.clone()))
        .collect()
}

/// Whether a line of `cls`'s body (start to end line), comments and docstrings blanked (fork `pythonMemberLines`,
/// name-matcher.ts:522-532), matches the fork's `^\s*(?:(?:self|cls)\.)?<member>\s*(?:=|:)`.
fn assigns_in_body(cls: &Node, member: &str, ctx: &dyn ResolutionContext) -> bool {
    let pattern = format!(r"^\s*(?:(?:self|cls)\.)?{}\s*(?:=|:)", ::regex::escape(member));
    let Some(assignment) = cached_regex(&pattern) else {
        return false;
    };
    let text = strip_comments_for_regex(&ctx.read_file(&cls.file_path).unwrap_or_default(), CommentLang::Python);
    let first = cls.start_line.saturating_sub(1) as usize;
    let count = (cls.end_line as usize).saturating_sub(first);
    text.split('\n').skip(first).take(count).any(|line| assignment.is_match(line))
}
