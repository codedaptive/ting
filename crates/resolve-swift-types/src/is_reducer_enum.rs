//! `SwiftTypes::is_reducer_enum`: is a case declared in a `@Reducer enum`?

use std::sync::OnceLock;

use regex::Regex;

use crate::swift_types::SwiftTypes;
use shared_model::Node;
use shared_model::NodeKind;

impl SwiftTypes<'_> {
    /// Whether this case is declared in a `@Reducer enum` (fork `isReducerEnum`): the innermost enum around it, with
    /// `@Reducer` on its first line or the line above (the node starts at its attributes, or after them).
    pub fn is_reducer_enum(&self, member: &Node) -> bool {
        static REDUCER: OnceLock<Regex> = OnceLock::new();
        let reducer = REDUCER.get_or_init(|| {
            Regex::new(r"@Reducer(?-u:\b)").expect("the attribute pattern is a valid regex")
        });
        let owner = self
            .ctx
            .get_nodes_in_file(&member.file_path)
            .into_iter()
            .filter(|t| {
                t.kind == NodeKind::Enum
                    && t.start_line <= member.start_line
                    && t.end_line >= member.end_line
            })
            .reduce(|inner, t| {
                if t.start_line >= inner.start_line {
                    t
                } else {
                    inner
                }
            });
        let Some(owner) = owner else {
            return false;
        };
        let Some(lines) = self.lines_of(&owner.file_path) else {
            return false;
        };
        let from = (owner.start_line as usize).saturating_sub(2);
        let to = (owner.start_line as usize + 1).min(lines.len());
        let text = lines.get(from..to).map_or(String::new(), |l| l.join(" "));
        reducer.is_match(&text)
    }
}
