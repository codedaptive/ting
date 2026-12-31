//! Done 11's answer rows for the tools beyond A1, A2 and A4: each answers the fixture's real answer
//! (the Xiu contract's rows in parts A to C, which docs/MISSION-tessera-2026-10-30.md:120 names).
use super::{
    imports_answer, inline_check_answer, judged, module_path_answer, orphaned_by_answer, parse_check_answer,
    reachable_answer, references_answer, tool_listed, XiuAnswers, XiuOwner, XiuVerdict, SPEC_TOOLS,
};

/// A judge of one tool's answers, by its row id, with the spec lines it checks and the owner of a judged answer: the
/// handler that writes that tool's answer, or None when the spec tool's owner owns it (A3).
type Judge = (&'static str, &'static str, fn(&XiuAnswers) -> Result<String, String>, Option<XiuOwner>);

const JUDGES: [Judge; 7] = [
    ("A3", ":17", parse_check_answer, None),
    ("B1", ":22-25", references_answer, Some(XiuOwner::References)),
    ("B2", ":27-29", reachable_answer, Some(XiuOwner::Reachable)),
    ("B3", ":31", orphaned_by_answer, Some(XiuOwner::OrphanedBy)),
    ("C1", ":35", module_path_answer, Some(XiuOwner::ModulePath)),
    ("C2", ":36", imports_answer, Some(XiuOwner::Imports)),
    ("C3", ":37-39", inline_check_answer, Some(XiuOwner::InlineCheck)),
];

/// `<ID>-answer` for A3, B1, B2, B3, C1, C2 and C3, in that order: FAIL `not listed` when `listed` lacks the tool (tool_listed)
/// (done-11.sh then makes no call), owned by the spec tool's owner (the registry for B1 to C3); else the row's judge
/// on its cases, owned by the handler that writes that tool's answer, or for A3 by the spec tool's owner.
pub fn judge_unserved(answers: &XiuAnswers, listed: &[String]) -> Vec<XiuVerdict> {
    JUDGES
        .iter()
        .filter_map(|&(row, spec_line, judge, answer_owner)| {
            let tool = SPEC_TOOLS.iter().find(|tool| tool.row == row)?;
            let (owner, result) = if tool_listed(listed, tool.mcp_name) {
                (answer_owner.unwrap_or(tool.owner), judge(answers))
            } else {
                (tool.owner, Err("not listed".to_string()))
            };
            Some(judged(&format!("{row}-answer"), spec_line, owner, result))
        })
        .collect()
}
