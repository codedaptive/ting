//! `is_vb_module`: whether a VB.NET owner, by qualified name, is a `Module`.

use std::sync::LazyLock;

use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, NodeKind};
use regex::Regex;

/// A `Module` head line, after any attribute blocks and access or `Partial` modifiers.
static MODULE_HEAD: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)^\s*(?:<[^>]*>\s*)*(?:(?:Public|Friend|Private|Partial)\s+)*Module\s").ok()
});

/// Whether a VB.NET class node of qualified name `owner_qn` is a `Module` (fork `isModule`, vbnet-receivers.ts:496-508):
/// one of its raw lines from its start line through the two after it is a `Module` head. The window is the fork's
/// exactly: a `Module` written under three or more attribute lines is not seen as one, as TaskbarX's
/// `Friend Module MySettingsProperty` is not.
pub fn is_vb_module(owner_qn: &str, ctx: &dyn ResolutionContext) -> bool {
    let Some(head) = MODULE_HEAD.as_ref() else {
        return false;
    };
    ctx.get_nodes_by_qualified_name(owner_qn).iter().any(|n| {
        n.language == Language::Vbnet
            && n.kind == NodeKind::Class
            && ctx.read_file(&n.file_path).is_some_and(|text| {
                text.lines()
                    .skip(n.start_line.saturating_sub(1) as usize)
                    .take(3)
                    .any(|line| head.is_match(line))
            })
    })
}
