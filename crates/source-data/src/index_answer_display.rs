//! `Display for IndexAnswer`: the plain words a tool or `changed` shows a user.

use std::fmt;

use crate::index_answer::IndexAnswer;

/// One short phrase per answer, for the server's not-indexed reply (spec rule 35) and `changed` (rule 38).
impl fmt::Display for IndexAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            IndexAnswer::Indexed => "indexed",
            IndexAnswer::OutsideRoot => "outside the project root",
            IndexAnswer::Missing => "no file at this path",
            IndexAnswer::NotAFile => "not a file",
            IndexAnswer::Excluded => "excluded by the project's exclude patterns",
            IndexAnswer::Ignored => {
                "ignored by discovery (.gitignore, a built-in default, a .git or index folder, a folder already \
                 walked under another path, or not listed by git)"
            }
            IndexAnswer::NotSource => "not a language Ting parses",
        })
    }
}
