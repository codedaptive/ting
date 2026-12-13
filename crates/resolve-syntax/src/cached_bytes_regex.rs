//! `cached_bytes_regex`: compiled byte regexes shared by pattern text, so a pattern built from a name compiles once
//! per thread.

use regex::bytes::Regex;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

/// Entries one thread keeps before its cache is cleared.
const BUDGET: usize = 512;

/// The compiled byte `pattern`, from this thread's cache when it is there. A pattern built from a name repeats across
/// the references of one name, so compiling each once saves a compile per reference; the 512-pattern per-thread
/// budget bounds retention as more names are seen (a full cache is cleared, then filled again). A byte regex matches
/// text that need not be UTF-8 (a window cut inside a character) and accepts `(?-u:…)` classes that match any byte.
/// `None` when `pattern` does not compile; an invalid pattern is not cached.
pub fn cached_bytes_regex(pattern: &str) -> Option<Arc<Regex>> {
    thread_local! {
        static PATTERNS: RefCell<HashMap<String, Arc<Regex>>> = RefCell::new(HashMap::new());
    }
    PATTERNS.with(|patterns| {
        let mut patterns = patterns.borrow_mut();
        if let Some(regex) = patterns.get(pattern) {
            return Some(Arc::clone(regex));
        }
        let regex = Arc::new(Regex::new(pattern).ok()?);
        if patterns.len() >= BUDGET {
            patterns.clear();
        }
        patterns.insert(pattern.to_string(), Arc::clone(&regex));
        Some(regex)
    })
}
