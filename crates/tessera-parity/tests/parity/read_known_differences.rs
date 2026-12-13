//! Reads the known-differences list, known-differences.tsv.
use crate::known_difference::KnownDifference;

/// The rows in `text`: one per line, tab-separated `id`, `handling`, `where`, `difference`, `reason`, `source`.
/// `handling` is `normalise:<from>=><to>` (`\s` in either literal stands for a space, so a trailing one survives
/// editors; a leading `\<`, the word-start mark normalise_text reads, is passed through unchanged, and so is a
/// leading `\R`, normalise_text's regex mark, whose rest must compile as a regex; a leading `\X`, the expanding
/// regex only output_text_strips uses, is refused) or
/// `answers:<pattern>,<pattern>...` (`answers:-` for none) or `json-key:<key>` (one non-empty top-level JSON key,
/// no comma or space). Blank lines and `#` comments are skipped.
/// A malformed row is an error naming its line number: a half-written row must never excuse a difference.
pub fn read_known_differences(text: &str) -> Result<Vec<KnownDifference>, String> {
    let mut known = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let bad = |what: &str| format!("known differences line {}: {what}", n + 1);
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() != 6 || f.iter().any(|x| x.trim().is_empty()) {
            return Err(bad("want id, handling, where, difference, reason, source"));
        }
        let (normalise, answers, json_key) = handling(f[1]).map_err(bad)?;
        known.push(KnownDifference {
            id: f[0].into(),
            normalise,
            answers,
            json_key,
            where_shown: f[2].into(),
            difference: f[3].into(),
            reason: f[4].into(),
            source: f[5].into(),
        });
    }
    Ok(known)
}

/// A row's handling field as its normalise mapping, answer patterns and JSON key, or what is wrong with it.
fn handling(field: &str) -> Result<Handling, &'static str> {
    if let Some(map) = field.strip_prefix("normalise:") {
        return Ok((Some(normalise(map)?), Vec::new(), None));
    }
    if let Some(list) = field.strip_prefix("answers:") {
        let patterns: Vec<String> = list
            .split(',')
            .filter(|p| *p != "-")
            .map(String::from)
            .collect();
        if patterns.iter().any(|p| !well_formed(p)) {
            return Err("an answer pattern is not tool/query@language");
        }
        return Ok((None, patterns, None));
    }
    match field.strip_prefix("json-key:") {
        Some(key) if key.is_empty() || key.contains([',', ' ']) => {
            Err("json-key wants one non-empty key, no comma or space")
        }
        Some(key) => Ok((None, Vec::new(), Some(key.to_string()))),
        None => Err("handling is normalise:..., answers:... or json-key:..."),
    }
}

type Handling = (Option<(String, String)>, Vec<String>, Option<String>);

/// A `normalise:` mapping `<from>=><to>` with `\s` spelled out as a space.
fn normalise(map: &str) -> Result<(String, String), &'static str> {
    let (from, to) = map.split_once("=>").ok_or("normalise wants <from>=><to>")?;
    if from.is_empty() {
        return Err("normalise wants a non-empty <from>");
    }
    let from = from.replace("\\s", " ");
    // Checked as normalise_text will compile it, after `\s` becomes a space.
    if let Some(pattern) = from.strip_prefix("\\R") {
        regex::Regex::new(pattern).map_err(|_| "normalise \\R wants a valid regex")?;
    }
    if from.starts_with("\\X") {
        return Err("normalise \\X is not a row form (output_text_strips' expanding regex)");
    }
    Ok((from, to.replace("\\s", " ")))
}

/// `tool/query@language`, each part non-empty.
fn well_formed(pattern: &str) -> bool {
    let Some((answer, language)) = pattern.rsplit_once('@') else {
        return false;
    };
    let Some((tool, query)) = answer.split_once('/') else {
        return false;
    };
    ![tool, query, language].iter().any(|p| p.is_empty())
}
