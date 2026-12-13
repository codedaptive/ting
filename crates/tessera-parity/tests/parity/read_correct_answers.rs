//! Reads a hand-checked correct-answer list, correct/<language>.tsv.
use crate::answer_key::AnswerKey;
use crate::correct_answer::CorrectAnswer;

/// The entries in `text`: one per line, tab-separated `id`, `tool/query` (the answer), `under`, then one or more
/// `field=value` pairs. Blank lines and `#` comments are skipped. A malformed line is an error naming its line
/// number, so a typo never becomes a check that cannot fail.
pub fn read_correct_answers(text: &str) -> Result<Vec<CorrectAnswer>, String> {
    let mut entries = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let bad = |what: &str| format!("correct answers line {}: {what}", n + 1);
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() < 4 {
            return Err(bad("want id, tool/query, under, field=value..."));
        }
        let (tool, query) = fields[1]
            .split_once('/')
            .ok_or_else(|| bad("the answer is not tool/query"))?;
        let pairs = fields[3..]
            .iter()
            .map(|p| {
                p.split_once('=')
                    .map(|(k, v)| (k.to_string(), v.to_string()))
            })
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| bad("a pair is not field=value"))?;
        entries.push(CorrectAnswer {
            id: fields[0].into(),
            answer: AnswerKey::new(tool, query),
            under: fields[2].into(),
            fields: pairs,
        });
    }
    Ok(entries)
}
