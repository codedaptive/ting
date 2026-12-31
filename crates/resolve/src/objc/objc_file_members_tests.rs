// codechi:test rit
//! What each Objective-C class one file declares has (fork `objcFileMembers`, name-matcher.ts:8493-8587).

use std::collections::HashMap;

use super::objc_class_members::ObjcClassMembers;
use super::objc_file_members::objc_file_members;
use ::resolve_base::context::MemoryContext;

fn members(source: &str) -> HashMap<String, ObjcClassMembers> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("F.m", source);
    objc_file_members("F.m", &ctx)
}

fn map(list: &[(&str, &str)]) -> HashMap<String, String> {
    list.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect()
}

fn props(list: &[(&str, &str, bool)]) -> HashMap<String, (String, bool)> {
    list.iter().map(|(k, v, c)| ((*k).into(), ((*v).into(), *c))).collect()
}

const HEADER: &str = "#import \"Collections.h\"\n@interface OFHTTPResponse : OFObject\n    <OFCopying>\n{\n\tOFDictionary *_headers;\n}\n@property (nonatomic, copy) OFArray *cookies;\n@end\n";

#[test]
fn zut_an_interface_ivar_block_after_a_head_over_two_lines_then_its_properties() {
    for source in [HEADER.to_string(), HEADER.replace('\n', "\r\n")] {
        let tables = members(&source);
        let t = &tables["OFHTTPResponse"];
        assert_eq!(t.ivars, map(&[("_headers", "OFDictionary")]));
        assert!(t.own_ivars.is_empty());
        assert_eq!(t.properties, props(&[("cookies", "OFArray", false)]));
    }
}

#[test]
fn zut_a_property_over_lines_past_a_comment_and_a_protocol_list() {
    let source = "@interface S : R <A,\n    B>\n/**\n * @brief The fields.\n */\n@property OF_NULLABLE_PROPERTY (copy, nonatomic)\n    OFArray *trailerFields;\n@end\n";
    assert_eq!(members(source)["S"].properties, props(&[("trailerFields", "OFArray", false)]));
}

#[test]
fn zut_extension_and_implementation_ivars_are_own_and_synthesize_names_an_ivar() {
    let source = "@interface S ()\n@property (nonatomic) OFArray *pending;\n@end\n\n@implementation S\n{\n\tOFArray *_trailers, *_parts; // listed\n\tOFDictionary *mFields;\n}\n@synthesize pending = mPending;\n\n- (id)m\n{\n\tOFString *local;\n\treturn nil;\n}\n@end\n";
    let tables = members(source);
    let t = &tables["S"];
    assert!(t.ivars.is_empty());
    assert_eq!(t.own_ivars, map(&[("_trailers", "OFArray"), ("_parts", "OFArray"), ("mFields", "OFDictionary")]));
    assert_eq!(t.properties, props(&[("pending", "OFArray", false)]));
    assert_eq!(t.synthesized, map(&[("mPending", "pending")]));
}

#[test]
fn zut_a_category_s_property_is_marked_and_the_first_declaration_stands() {
    let source = "@interface S (Extras)\n@property (copy) OFArray *a;\n@property (copy) OFString *a;\n@end\n";
    assert_eq!(members(source)["S"].properties, props(&[("a", "OFArray", true)]));
}

#[test]
fn zut_nothing_outside_a_class_or_in_a_method_body_or_a_comment() {
    let source = "OFArray *_global;\n@implementation S\n- (void)m\n{\n  OFArray *_inBody;\n}\n// @synthesize x = y;\n@end\n@property OFArray *stray;\n";
    let tables = members(source);
    assert_eq!(tables.len(), 1);
    assert_eq!(tables["S"], ObjcClassMembers::default());
}

/// Fork bug, ported as the fork has it: the first code after a head opens the ivar block when it
/// holds a `{` (name-matcher.ts:8547-8551 at 4fdda779), so a method written `- (void)m {` right after
/// `@implementation S` has its body's declarations read as ivars.
#[test]
fn zut_fork_bug_a_first_method_with_its_brace_on_its_line_reads_as_the_ivar_block() {
    let source = "@implementation S\n- (void)m {\n  OFArray *_inBody;\n}\n@end\n";
    assert_eq!(members(source)["S"].own_ivars, map(&[("_inBody", "OFArray")]));
}

/// The correct answer for the fork bug above: a method body is never an ivar block.
#[test]
#[ignore = "fork bug (first code after a head opens the ivar block, nm:8547-8551 at 4fdda779): correct answer"]
fn zut_correct_a_first_method_with_its_brace_on_its_line_declares_no_ivars() {
    let source = "@implementation S\n- (void)m {\n  OFArray *_inBody;\n}\n@end\n";
    assert!(members(source)["S"].own_ivars.is_empty());
}

#[test]
fn zut_an_unreadable_file_declares_nothing() {
    assert!(objc_file_members("missing.m", &MemoryContext::default()).is_empty());
}
