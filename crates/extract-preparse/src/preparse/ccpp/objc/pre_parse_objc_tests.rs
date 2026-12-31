// codechi:test zut
use std::borrow::Cow;

use super::pre_parse_objc;

// objc.ts preParse: a source with nothing to rewrite is returned as it is.
#[test]
fn zut_a_source_without_macros_is_borrowed() {
    let src = "@interface A : NSObject\n@end\n";
    assert!(matches!(pre_parse_objc(src), Cow::Borrowed(s) if s == src));
}

// objc.ts preParse: the Foundation enum rewrite runs first, then the lone macro above it is blanked in place.
#[test]
fn zut_rewrites_foundation_enums_and_blanks_lone_macros() {
    let src = "NS_ASSUME_NONNULL_BEGIN\ntypedef NS_ENUM(NSInteger, Mode) {\n    ModeA\n};\n";
    let expected = format!("{}\n        enum               Mode  {{\n    ModeA\n}};\n", " ".repeat(23));
    assert_eq!(pre_parse_objc(src), expected);
}

// OBJC_LONE_MACROS: a macro above `@end` is blanked; a method body's sole macro stays.
#[test]
fn zut_blanks_above_directives_and_keeps_sole_body_macros() {
    let src = "@implementation A\n- (void)m\n{\n\tOF_UNRECOGNIZED_SELECTOR\n}\nOF_SINGLETON_METHODS\n@end\n";
    let expected = format!("@implementation A\n- (void)m\n{{\n\tOF_UNRECOGNIZED_SELECTOR\n}}\n{}\n@end\n", " ".repeat(20));
    assert_eq!(pre_parse_objc(src), expected);
}

// The passes count UTF-16 code units, so text with characters outside the BMP keeps its length and its blanks.
#[test]
fn zut_keeps_offsets_past_astral_characters() {
    let src = "// 😀\nNS_ASSUME_NONNULL_END\n";
    assert_eq!(pre_parse_objc(src), format!("// 😀\n{}\n", " ".repeat(21)));
}
