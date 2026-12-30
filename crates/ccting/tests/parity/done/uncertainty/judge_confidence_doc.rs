//! Rule 51 on the resolve lane's document: it lists the confidence values and says what they mean.
use crate::done::{RuleOutcome, RuleVerdict};

/// The document the verdict names, as the repository holds it.
const DOC: &str = "docs/lanes/resolve.md";
const SECTION: &str = "## Confidence values";

/// One rule 51 verdict on `doc`, the text of docs/lanes/resolve.md (SPEC-ting-server rule 51). Its
/// `## Confidence values` section (to the next `## ` heading) says the score is `not a probability`, and holds a
/// table whose header names `Value`, `Method` and `Case` columns, with at least one value row. A value row's Value
/// cell holds scores between 0 and 1 (a `rule` row, which states how scores compete, holds none) and its Method
/// and Case cells are filled. Each value in `recorded` (every distinct confidence the judged index records on an
/// edge, as bin/done-14.sh writes answers/confidences.txt) is one the table lists; a value that is not a number is
/// never listed. With the document sound and `recorded` empty (the values were not read), the verdict is NOT RUN.
/// The owner is the section's line.
pub fn judge_confidence_doc(doc: &str, recorded: &[&str]) -> RuleVerdict {
    let lines: Vec<&str> = doc.lines().collect();
    let start = lines.iter().position(|line| line.trim_end() == SECTION);
    let verdict = |line: Option<usize>, failure: Option<String>| RuleVerdict {
        rule: 51,
        answer: DOC.to_string(),
        line,
        outcome: failure.map_or(RuleOutcome::Pass, RuleOutcome::Fail),
        owner: format!("resolve {DOC}{}", start.map(|at| format!(":{}", at + 1)).unwrap_or_default()),
    };
    let Some(start) = start else {
        return verdict(None, Some(format!("no `{SECTION}` section")));
    };
    let section: Vec<&str> =
        lines[start + 1..].iter().copied().take_while(|line| !line.starts_with("## ")).collect();
    if !section.iter().any(|line| line.to_lowercase().contains("not a probability")) {
        return verdict(Some(start + 1), Some("the section does not say the score is not a probability".into()));
    }
    let cells = |line: &str| line.trim().trim_matches('|').split('|').map(str::trim).map(str::to_string).collect::<Vec<_>>();
    let Some(header) = section.iter().position(|line| {
        let names = cells(line);
        ["Value", "Method", "Case"].iter().all(|name| names.iter().any(|cell| cell == name))
    }) else {
        return verdict(Some(start + 1), Some("no table with Value, Method and Case columns".into()));
    };
    let names = cells(section[header]);
    let column = |name: &str| names.iter().position(|cell| cell == name).unwrap_or(0);
    let columns = [column("Value"), column("Method"), column("Case")];
    let mut listed: Vec<f64> = Vec::new();
    for (at, line) in section.iter().enumerate().skip(header + 2).take_while(|(_, line)| line.starts_with('|')) {
        let Some(scores) = row_scores(&cells(line), columns) else {
            return verdict(Some(start + at + 2), Some("a row lacks a score between 0 and 1, its method or its case".into()));
        };
        listed.extend(scores);
    }
    if listed.is_empty() {
        return verdict(Some(start + header + 2), Some("the table lists no value".into()));
    }
    if recorded.is_empty() {
        let outcome = RuleOutcome::NotRun("the index's confidence values were not read".into());
        return RuleVerdict { outcome, ..verdict(None, None) };
    }
    let unlisted: Vec<&str> = recorded
        .iter()
        .copied()
        .filter(|value| !value.parse::<f64>().is_ok_and(|score| listed.contains(&score)))
        .collect();
    if unlisted.is_empty() {
        return verdict(None, None);
    }
    let why = format!("the index records confidence {}, which the table does not list", unlisted.join(", "));
    verdict(Some(start + 1), Some(why))
}

/// A table row's scores: none for a `rule` row; each number of its Value cell for a value row (a number has a `.`,
/// or is 0 or 1, so the `2` of `0.9 ×2` is a count, not a score). None when a value row has no score, a score
/// outside 0 to 1, or an empty (or `—`) Method or Case cell.
fn row_scores(row: &[String], [value, method, case]: [usize; 3]) -> Option<Vec<f64>> {
    let get = |i: usize| row.get(i).map(String::as_str).unwrap_or("");
    if get(value) == "rule" {
        return Some(Vec::new());
    }
    let scores: Vec<f64> = get(value)
        .split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .filter(|token| token.contains('.') || *token == "0" || *token == "1")
        .filter_map(|token| token.parse().ok())
        .collect();
    let filled = |cell: &str| !cell.is_empty() && cell != "—";
    let fits = !scores.is_empty() && scores.iter().all(|score| (0.0..=1.0).contains(score));
    (fits && filled(get(method)) && filled(get(case))).then_some(scores)
}
