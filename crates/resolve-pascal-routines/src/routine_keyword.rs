//! `routine_keyword`: the keyword that declares a Pascal routine.

use std::sync::OnceLock;

use resolve_base_model::context::{file_lines, ResolutionContext};
use shared_model::Node;
use regex::Regex;

use crate::line_text::line_text;
use resolve_pascal_outline::PascalMemo;

fn keyword_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)\b(function|procedure|constructor|destructor|operator)\s").expect("literal regex"))
}

/// The first of `function`, `procedure`, `constructor`, `destructor` and `operator` on the routine's first line,
/// lowercased, or `None` (the fork's `routineKeyword`, pascal-scope.ts:1237-1246).
pub fn routine_keyword(routine: &Node, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Option<&'static str> {
    let hit = memo.keywords.borrow().get(&routine.id).copied();
    if let Some(hit) = hit {
        return hit;
    }
    let lines = file_lines(ctx, &routine.file_path).unwrap_or_default();
    let keyword = keyword_re().captures(line_text(&lines, routine.start_line)).and_then(|c| {
        match c[1].to_ascii_lowercase().as_str() {
            "function" => Some("function"),
            "procedure" => Some("procedure"),
            "constructor" => Some("constructor"),
            "destructor" => Some("destructor"),
            "operator" => Some("operator"),
            _ => None,
        }
    });
    memo.keywords.borrow_mut().insert(routine.id.clone(), keyword);
    keyword
}
