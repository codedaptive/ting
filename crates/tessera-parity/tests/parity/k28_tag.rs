//! Label status-supported result loss without excusing the difference.
use crate::answer_set::AnswerSet;
use crate::difference::Difference;

pub fn k28_tag(diff: &Difference, left: &AnswerSet, right: &AnswerSet) -> Option<&'static str> {
    let Difference::Differs { key, .. } = diff else { return None; };
    let lines = |text: &String| text.lines().filter(|line| !line.trim().is_empty()).count();
    if lines(right.get(key)?) >= lines(left.get(key)?) { return None; }
    let evidence = |needle: &str| right.iter().any(|(key, text)| key.tool == "status" && text.contains(needle));
    let unresolved = evidence("**Pending resolution:**");
    match key.tool.as_str() {
        "callers" | "callees" | "impact" if unresolved => Some("unresolved (unresolved references)"),
        "search" if unresolved || evidence("no search sidecar") => Some("unresolved (search missing results)"),
        _ => None,
    }
}
