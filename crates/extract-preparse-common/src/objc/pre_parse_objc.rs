//! `pre_parse_objc`: the fork's `objcExtractor.preParse` (`languages/objc.ts`).

use std::borrow::Cow;

use super::super::shared::{blank_lone_macro_lines, rewrite_foundation_enum_macros, LoneMacroRules};

/// The Objective-C source tree-sitter parses: Foundation enum macros rewritten (`typedef NS_ENUM(NSInteger, Name) {`
/// reads as `enum Name {`), then lone macro lines blanked under Objective-C's rules. A macro alone on its line, like
/// `NS_ASSUME_NONNULL_BEGIN`, reads to the parser as the start of a declaration and swallows the `typedef` or
/// `@interface` below it. Works on UTF-16 code units and keeps every offset, as the fork does.
pub fn pre_parse_objc(source: &str) -> Cow<'_, str> {
    let units: Vec<u16> = source.encode_utf16().collect();
    let out = blank_lone_macro_lines(&rewrite_foundation_enum_macros(&units), &LoneMacroRules::OBJC);
    if out == units {
        Cow::Borrowed(source)
    } else {
        Cow::Owned(String::from_utf16_lossy(&out))
    }
}
