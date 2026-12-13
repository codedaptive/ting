//! `extract_prose_candidates`: the fork's `extractProseCandidates` (identifier-segments.ts).

use std::collections::HashSet;
use std::sync::OnceLock;

use regex::Regex;

use crate::normalize_prose_word;
use search_text::js_length;

/// A prompt's first words carry its subject; the vocabulary lookup cost scales with this cap.
const MAX_PROSE_CANDIDATES: usize = 16;
/// "the"/"des"/"une"/"fix" out; "auth"/"flow"/"path" in.
const MIN_PROSE_CHARS: usize = 4;
/// An unsegmented-script sentence is one giant run: skip it.
const MAX_PROSE_CHARS: usize = 24;

/// English prompt words that never show a symbol was named: function words, filler, common dev verbs and words
/// about code rather than of it. English only on purpose: identifiers are written in English, so only English prose
/// collides with their segments. Domain nouns (`state`, `order`) stay out: they are the signal.
const ENGLISH_PROSE_STOPWORDS: &str = "\
    about above actually after again against almost along also always another anything around away back because \
    been before behind being below best better between both cannot come could does doing done down each either else \
    even ever every everything fine first from getting give goes going gone good great have having help here inside \
    instead into just keep know last least less like likely little look looking made make making many maybe mind \
    more most much must need needs never next nice none nothing okay only onto other otherwise over please pretty \
    probably quite rather really right same seem seems should show since some someone something somewhere soon still \
    such sure take than thank thanks that their them then there these they thing things think this those though \
    tried tries trying under until upon very want wants well went were what when which while will wish with within \
    without would wrong your yours \
    change changes check class classes code detail details directory error errors example examples file files folder \
    function functions issue issues line lines method methods name names problem problems project question questions \
    rename test tests type types update value values warning warnings work working write writing";

/// The candidate words of `prompt` for segment-vocabulary lookup, in order of appearance: runs of Unicode letters
/// and digits, each skipped when over 24 UTF-16 units, then normalized (`normalize_prose_word`), kept when 4 to 24
/// units long, not digit-only and not an English prose stopword; deduplicated, at most 16.
pub fn extract_prose_candidates(prompt: &str) -> Vec<String> {
    static RUN: OnceLock<Regex> = OnceLock::new();
    static DIGITS: OnceLock<Regex> = OnceLock::new();
    static STOP: OnceLock<HashSet<&'static str>> = OnceLock::new();
    let run_re = RUN.get_or_init(|| Regex::new(r"[\p{L}\p{N}]+").expect("valid regex"));
    let digits = DIGITS.get_or_init(|| Regex::new(r"^\p{N}+$").expect("valid regex"));
    let stop = STOP.get_or_init(|| ENGLISH_PROSE_STOPWORDS.split_whitespace().collect());
    let mut seen: Vec<String> = Vec::new();
    for run in run_re.find_iter(prompt) {
        if seen.len() >= MAX_PROSE_CANDIDATES {
            break;
        }
        if js_length(run.as_str()) > MAX_PROSE_CHARS {
            continue;
        }
        let w = normalize_prose_word(run.as_str());
        let len = js_length(&w);
        if !(MIN_PROSE_CHARS..=MAX_PROSE_CHARS).contains(&len)
            || digits.is_match(&w)
            || stop.contains(w.as_str())
        {
            continue;
        }
        if !seen.contains(&w) {
            seen.push(w);
        }
    }
    seen
}
