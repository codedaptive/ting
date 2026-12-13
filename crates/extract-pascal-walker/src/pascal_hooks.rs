//! Pascal's one AST hook is its pre-parse (`pascal.ts` `preParse: preParsePascal`).

use super::PascalExtractor;
use ::extract_base::tree_sitter::LanguageHooks;
use extract_pascal_preparse::pre_parse_pascal;
use std::borrow::Cow;

impl LanguageHooks for PascalExtractor {
    /// Blanks Delphi syntax the grammar has no rule for, such as a parameter attribute (`const [ref] A: Integer`),
    /// keeping offsets (#2545).
    fn pre_parse<'a>(&self, source: &'a str, _path: &str) -> Cow<'a, str> {
        Cow::Owned(pre_parse_pascal(source))
    }
}
