//! Reads an example's labels file.
use crate::scorecard::CASE_KINDS;
use crate::scorecard::LabelRow;
use crate::scorecard::LabelSet;

const ANSWERS: [&str; 6] = ["def", "callers", "callees", "reach", "reasons:callers", "reasons:reach"];

/// The labels in `text`. The first non-blank line is the header
/// `# example <name>; language <l>; kind <k>`, `k` one of CASE_KINDS. Every later line that is not blank and does not
/// start with `#` is a row of five tab-separated fields `id`, `answer`, `symbol`, `file`, `line`, `answer` one of
/// ANSWERS and `line` a number or `-`. Any other shape is an error naming its 1-based line, so a typo never becomes
/// a check that cannot fail.
pub fn read_labels(text: &str) -> Result<LabelSet, String> {
    let mut lines = text.lines().enumerate().skip_while(|(_, line)| line.trim().is_empty());
    let header = lines.next().map(|(_, line)| line).ok_or("labels: no header line")?;
    let mut set = read_header(header).ok_or_else(|| format!("labels: bad header {header:?}"))?;
    for (i, line) in lines.filter(|(_, line)| !line.trim().is_empty() && !line.starts_with('#')) {
        set.rows.push(read_row(line).map_err(|e| format!("labels line {}: {e}: {line:?}", i + 1))?);
    }
    Ok(set)
}

/// `# example <name>; language <l>; kind <k>`, with no rows yet.
fn read_header(line: &str) -> Option<LabelSet> {
    let (example, rest) = line.strip_prefix("# example ")?.split_once("; language ")?;
    let (language, kind) = rest.split_once("; kind ")?;
    CASE_KINDS.contains(&kind).then(|| LabelSet {
        example: example.into(),
        language: language.into(),
        kind: kind.into(),
        rows: Vec::new(),
    })
}

fn read_row(line: &str) -> Result<LabelRow, String> {
    let [id, answer, symbol, file, number] = line.split('\t').collect::<Vec<_>>()[..] else {
        return Err("want 5 tab-separated fields".into());
    };
    if !ANSWERS.contains(&answer) {
        return Err(format!("unknown answer {answer:?}"));
    }
    let line = match number {
        "-" => None,
        n => Some(n.parse().map_err(|_| format!("line {n:?} is not a number or -"))?),
    };
    Ok(LabelRow { id: id.into(), answer: answer.into(), symbol: symbol.into(), file: file.into(), line })
}
