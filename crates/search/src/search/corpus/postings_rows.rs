use std::collections::HashMap;

use super::build_base::PROGRESS_PULSE_EVERY;

pub(super) fn postings_rows<'a>(
    docs: &'a [(&'a str, &'a str, Vec<String>)],
    progress: &mut dyn FnMut(),
) -> (Vec<(&'a str, &'a str, i64)>, Vec<(&'a str, i64)>) {
    let mut postings = Vec::new();
    let mut lengths = Vec::with_capacity(docs.len());
    let mut frequencies = HashMap::new();
    for (id, _, tokens) in docs {
        for token in tokens {
            *frequencies.entry(token.as_str()).or_insert(0) += 1;
        }
        postings.extend(frequencies.drain().map(|(term, freq)| (term, *id, freq)));
        lengths.push((*id, tokens.len() as i64));
        if lengths.len() % PROGRESS_PULSE_EVERY == 0 {
            progress();
        }
    }
    postings.sort_unstable();
    lengths.sort_unstable();
    (postings, lengths)
}
