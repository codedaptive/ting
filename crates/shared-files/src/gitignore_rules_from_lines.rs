//! `GitignoreRules::from_lines`: the rules of a list of ignore-file lines.

use ::ignore::gitignore::{Gitignore, GitignoreBuilder};

use super::GitignoreRules;

impl GitignoreRules {
    /// The rules of `lines`, in order (a later line wins over an earlier one). Matching is case-insensitive, the npm
    /// `ignore` default the fork never changes. Braces are made literal first: git and npm `ignore` read `{a,b}`
    /// literally, where the `ignore` crate would read alternatives. A line that still does not compile is dropped and
    /// the rest kept, as the fork's `readGitignorePatterns` does.
    pub fn from_lines<S: AsRef<str>>(lines: &[S]) -> GitignoreRules {
        // Root "." so the matcher strips no prefix: every path handed to it is already relative to the rules' root.
        let mut builder = GitignoreBuilder::new(".");
        // The crate keeps this call fallible for compatibility; it has no failing case, so its result carries nothing.
        let _ = builder.case_insensitive(true);
        for line in lines {
            // A line that does not compile is skipped, keeping the rest.
            let _ = builder.add_line(None, &literal_braces(line.as_ref()));
        }
        GitignoreRules { matcher: builder.build().unwrap_or_else(|_| Gitignore::empty()) }
    }
}

/// `line` with each brace not already escaped by a backslash escaped.
fn literal_braces(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut escaped = false;
    for ch in line.chars() {
        if (ch == '{' || ch == '}') && !escaped {
            out.push('\\');
        }
        escaped = ch == '\\' && !escaped;
        out.push(ch);
    }
    out
}
