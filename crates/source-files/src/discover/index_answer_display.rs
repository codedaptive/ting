use std::fmt;

use crate::discover::IndexAnswer;

impl fmt::Display for IndexAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            IndexAnswer::Indexed => "indexed",
            IndexAnswer::OutsideRoot => "outside the project root",
            IndexAnswer::Missing => "no file at this path",
            IndexAnswer::NotAFile => "not a file",
            IndexAnswer::Excluded => "excluded by the project's exclude patterns",
            IndexAnswer::Ignored => {
                "ignored by discovery (.gitignore, .cctingignore, a built-in default, a .git or index folder, a folder \
                 already walked under another path, or not listed by git)"
            }
            IndexAnswer::NotSource => "not a language Ting parses",
        })
    }
}
