//! `vb_binding_patterns`: the compiled patterns that find a name's binding on a VB.NET line.
//!
//! The fork's patterns (vbnet-receivers.ts:214-258) use lookbehind and lookahead, which the `regex` crate lacks:
//! each pattern here is the fork's without them, and `vb_binding_on` checks the characters around a match by hand.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

use regex::Regex;

use crate::vb_patterns::VbPatterns;

/// The fork's `VB_PATTERNS` bound: past it the cache starts over.
const CACHE_BOUND: usize = 4096;

static CACHE: LazyLock<Mutex<HashMap<String, Arc<VbPatterns>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// The patterns for `name`, built once per lowercased name and kept in a bounded process-wide cache (fork
/// `patternsFor`, vbnet-receivers.ts:214-258).
pub(crate) fn vb_binding_patterns(name: &str) -> Option<Arc<VbPatterns>> {
    let key = name.to_lowercase();
    let mut cache = CACHE.lock().ok()?;
    if let Some(hit) = cache.get(&key) {
        return Some(Arc::clone(hit));
    }
    let patterns = Arc::new(build(&regex::escape(&key))?);
    if cache.len() >= CACHE_BOUND {
        cache.clear();
    }
    cache.insert(key, Arc::clone(&patterns));
    Some(patterns)
}

fn build(r: &str) -> Option<VbPatterns> {
    let re = |pattern: String| Regex::new(&format!("(?i){pattern}")).ok();
    Some(VbPatterns {
        name: re(r.to_string())?,
        as_clause: re(format!(r"{r}(\s*\([\s0-9,]*\))?\s*\??\s+As\s+(New\s+)?"))?,
        listed: re(format!(
            r"\b(?:Dim|Static)\s+(?:[A-Za-z_][A-Za-z0-9_]*\s*,\s*)*{r}\s*,[A-Za-z0-9_\s,]*?\bAs\s+"
        ))?,
        type_char: re(format!(
            r"(?:\b(?:Dim|Static|Const|ByVal|ByRef|Optional|ParamArray|Each|For|Using|Private|Public|Friend|Protected|Shared|ReadOnly|WithEvents)\s+|[,(]\s*){r}([$%&!#@])"
        ))?,
        inferred: re(format!(r"\b(?:Dim|Static|Const|Using)\s+{r}\s*="))?,
        for_each: re(format!(
            r"\bFor\s+Each\s+{r}\s+In\s+([^\n\r\x{{2028}}\x{{2029}}]+)$"
        ))?,
        loose: re(format!(
            r"\bFor\s+(?:Each\s+)?{r}\b|\b(?:From|Aggregate)\s+{r}\s+In\b|\bLet\s+{r}\s*=|\bCatch\s+{r}\b|\b(?:Function|Sub)\s*\((?:[^()]*,)?\s*(?:ByVal\s+|ByRef\s+)?{r}\s*[,)]"
        ))?,
    })
}
