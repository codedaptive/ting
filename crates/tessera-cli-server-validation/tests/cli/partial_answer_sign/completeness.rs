use super::*;

pub(super) fn signed(text: &str) -> String {
    format!(
        "{text}{}{PARTIAL_INDEX_SIGN}\n",
        if text.ends_with('\n') { "\n" } else { "\n\n" }
    )
}

/// The `not-indexed` detail of a sparse answer here: every fixture tracks one path outside `inside`, `outside/b.rs`,
/// which `sparse-checkout set inside` leaves out of the folder, hence 1.
const NOT_INDEXED: &str = "1 file not in the index";
/// Rule 46's reason kinds in its order, the order a completeness line and object list their reasons in.
const REASON_ORDER: [&str; 8] =
    ["unresolved", "name-only", "dynamic", "not-indexed", "stale", "cut-short", "incomplete-index", "not-run"];
/// The words that tell each kind's text detail apart, in `REASON_ORDER`'s order.
const REASON_WORDS: [&str; 8] = [
    "unresolved reference",
    "bound by name only",
    "dynamic dispatch can reach",
    "not in the index",
    "on disk from the index",
    "cut short by",
    "last build or sync did not finish",
    "query not run",
];
const NOT_INDEXED_RANK: usize = 3;

/// `callers`, `impact` and `orphans`: the three answers whose completeness counts the paths a sparse folder does not
/// hold.
pub(super) fn counts_unheld(command: &str) -> bool {
    matches!(command, "callers" | "impact" | "orphans")
}

/// `text` with `NOT_INDEXED` added to its one completeness line at its rule-46 place: `Complete.` becomes
/// `May be missing edges: 1 file not in the index`. Fails when the line is missing, a detail's kind cannot be told,
/// or the line already has a `not-indexed` reason, whose summed count this file cannot know.
pub(super) fn with_not_indexed_line(text: &str) -> String {
    const MISSING: &str = "May be missing edges: ";
    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_string).collect();
    let at: Vec<usize> = (0..lines.len())
        .filter(|&i| {
            let line = lines[i].trim_end_matches('\n');
            line == "Complete." || line.starts_with(MISSING)
        })
        .collect();
    assert_eq!(at.len(), 1, "expected one completeness line in the full answer: {text:?}");
    let line = lines[at[0]].trim_end_matches('\n').to_string();
    let mut details: Vec<&str> = line.strip_prefix(MISSING).map_or_else(Vec::new, |rest| rest.split("; ").collect());
    let rank = |detail: &str| {
        let kinds: Vec<usize> = (0..REASON_WORDS.len()).filter(|&k| detail.contains(REASON_WORDS[k])).collect();
        assert_eq!(kinds.len(), 1, "cannot tell the kind of {detail:?} to place {NOT_INDEXED:?} in {line:?}");
        kinds[0]
    };
    let ranks: Vec<usize> = details.iter().map(|detail| rank(detail)).collect();
    assert!(!ranks.contains(&NOT_INDEXED_RANK), "the full answer already counts not-indexed files: {line:?}");
    let place = ranks.iter().position(|&r| r > NOT_INDEXED_RANK).unwrap_or(details.len());
    details.insert(place, NOT_INDEXED);
    let end = &lines[at[0]][line.len()..];
    lines[at[0]] = format!("{MISSING}{}{end}", details.join("; "));
    lines.concat()
}

/// `text` parsed and masked (`masked_json`), with `{"kind": "not-indexed", "detail": NOT_INDEXED}` inserted into
/// `completeness.reasons` at its rule-46 place and `complete` false. Fails as `with_not_indexed_line` does.
pub(super) fn with_not_indexed_json(text: &str) -> Value {
    let mut value = masked_json(text);
    let completeness = value["completeness"].as_object_mut().unwrap_or_else(|| panic!("no completeness: {text}"));
    let reasons = completeness["reasons"].as_array_mut().unwrap_or_else(|| panic!("no reasons: {text}"));
    let ranks: Vec<usize> = reasons
        .iter()
        .map(|reason| {
            REASON_ORDER.iter().position(|kind| reason["kind"] == *kind).unwrap_or_else(|| panic!("unknown kind: {reason}"))
        })
        .collect();
    assert!(!ranks.contains(&NOT_INDEXED_RANK), "the full answer already counts not-indexed files: {text}");
    let place = ranks.iter().position(|&r| r > NOT_INDEXED_RANK).unwrap_or(reasons.len());
    reasons.insert(place, json!({"kind": REASON_ORDER[NOT_INDEXED_RANK], "detail": NOT_INDEXED}));
    completeness["complete"] = false.into();
    value
}
