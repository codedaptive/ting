//! `copybook_member_tokens`: the words of a query that could name a copybook member.

use std::collections::HashSet;
use std::sync::OnceLock;

use regex::Regex;

/// Most query tokens looked up: a pasted paragraph must not become 200 probes.
const MAX_MEMBER_TOKENS: usize = 16;

/// A COBOL word: letters, digits, hyphens and the national characters `$ # @` (`CVACT01Y`, `CUST-REC`,
/// `DFH$AID`), wider than the identifier shapes symbol extraction knows.
fn cobol_word() -> &'static Regex {
    static WORD: OnceLock<Regex> = OnceLock::new();
    WORD.get_or_init(|| Regex::new(r"[A-Za-z0-9$#@][A-Za-z0-9$#@-]*").expect("a fixed pattern"))
}

/// The tokens of `query` that could name a member, trailing hyphens stripped, each once ignoring case, at most
/// 16. A token needs three characters and a letter. In a query of several words a plain lowercase word is
/// English, not a member (members are written as the code writes them: `CUSTOMER`, `cvact01y`); a one-word query
/// is a name lookup whatever its case.
pub fn copybook_member_tokens(query: &str) -> Vec<String> {
    let words: Vec<&str> = cobol_word()
        .find_iter(query)
        .map(|m| m.as_str().trim_end_matches('-'))
        .collect();
    let lone = words.len() == 1;
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for token in words {
        let plain_lowercase = !token.is_empty() && token.bytes().all(|b| b.is_ascii_lowercase());
        if token.len() < 3
            || !token.bytes().any(|b| b.is_ascii_alphabetic())
            || (!lone && plain_lowercase)
        {
            continue;
        }
        if !seen.insert(token.to_uppercase()) {
            continue;
        }
        out.push(token.to_string());
        if out.len() >= MAX_MEMBER_TOKENS {
            break;
        }
    }
    out
}
