//! Scores one tool's answers on one example against its labels.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::scorecard::add_bands;
use crate::scorecard::add_tally;
use crate::scorecard::answer_entries;
use crate::scorecard::band_tally;
use crate::scorecard::match_entries;
use crate::scorecard::reason_kinds;
use crate::scorecard::ExampleScore;
use crate::scorecard::LabelRow;
use crate::scorecard::LabelSet;

/// The score of `set` on `labels`. Rows are grouped by (answer, id) in first-seen
/// order. A core group's answer is read by answer_entries and matched with match_entries; its tally
/// adds into `answers[answer]`, and for callers, callees and reach its right and wrong entries, by
/// band, into `bands` (a `def` answer has no edge to band; a band reads an edge's confidence,
/// server spec rules 49-51). An absent answer
/// misses every expected row and returns nothing. A `reasons:X` group reads the kinds of answer X
/// (reason_kinds, server spec rule 45): each row adds 1 to `reasons.1`, and 1 to `reasons.0` when
/// the kinds hold its symbol. `misses` gets one line per missed row, wrong entry and reason not
/// named, in group order; an absent core answer gets one `no answer` line instead.
pub fn score_example(labels: &LabelSet, set: &AnswerSet) -> ExampleScore {
    let mut score = ExampleScore {
        example: labels.example.clone(),
        language: labels.language.clone(),
        kind: labels.kind.clone(),
        ..ExampleScore::default()
    };
    for ((answer, id), rows) in groups(&labels.rows) {
        let head = format!("{} {answer}/{id}:", labels.example);
        let text = |tool: &str| set.get(&AnswerKey::new(tool, id)).map(String::as_str);
        match answer.strip_prefix("reasons:") {
            Some(core) => score_reasons(&mut score, &head, &rows, text(core)),
            None => score_core(&mut score, &head, (answer, id), &rows, text(answer)),
        }
    }
    score
}

/// The rows grouped by (answer, id), groups and rows in first-seen order.
fn groups(rows: &[LabelRow]) -> Vec<((&str, &str), Vec<LabelRow>)> {
    let mut out: Vec<((&str, &str), Vec<LabelRow>)> = Vec::new();
    for row in rows {
        let key = (row.answer.as_str(), row.id.as_str());
        match out.iter_mut().find(|(k, _)| *k == key) {
            Some((_, group)) => group.push(row.clone()),
            None => out.push((key, vec![row.clone()])),
        }
    }
    out
}

fn score_core(
    score: &mut ExampleScore,
    head: &str,
    (answer, id): (&str, &str),
    rows: &[LabelRow],
    text: Option<&str>,
) {
    let entries = text
        .map(|text| answer_entries(answer, id, text))
        .unwrap_or_default();
    let found = match_entries(rows, &entries);
    add_tally(
        score.answers.entry(answer.to_string()).or_default(),
        found.tally,
    );
    if matches!(answer, "callers" | "callees" | "reach") {
        add_bands(&mut score.bands, &band_tally(&found.right, &found.wrong));
    }
    if text.is_none() {
        score.misses.push(format!("{head} no answer"));
        return;
    }
    for row in &found.missed {
        let line = row
            .line
            .map_or_else(|| "-".to_string(), |line| line.to_string());
        score
            .misses
            .push(format!("{head} missing {} {}:{line}", row.symbol, row.file));
    }
    for entry in &found.wrong {
        score.misses.push(format!(
            "{head} wrong {} {}:{}",
            entry.symbol, entry.file, entry.line
        ));
    }
}

fn score_reasons(score: &mut ExampleScore, head: &str, rows: &[LabelRow], text: Option<&str>) {
    let kinds = text.and_then(reason_kinds).unwrap_or_default();
    for row in rows {
        score.reasons.1 += 1;
        if kinds.contains(&row.symbol) {
            score.reasons.0 += 1;
        } else {
            score
                .misses
                .push(format!("{head} reason not named {}", row.symbol));
        }
    }
}
