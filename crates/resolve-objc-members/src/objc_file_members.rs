//! `objc_file_members`: what each Objective-C class one file declares has.

use std::collections::HashMap;

use crate::objc_class_members::ObjcClassMembers;
use crate::objc_member_scan::ObjcMemberScan;
use crate::objc_scan_line::objc_scan_line;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;

/// What each Objective-C class `file_path` declares has, by class name (fork `objcFileMembers`,
/// name-matcher.ts:8493-8587): read from `@interface`s (a header's, a class extension's or a category's: the ivar
/// block right after the head, then `@property` declarations) and from an `@implementation`'s ivar block and
/// `@synthesize` lines, not a method body, with one exception kept from the fork
/// (name-matcher.ts:8547-8551 at 4fdda779): a first method right after an `@implementation` head whose `{` sits on its
/// own signature line is read as the ivar block, so its body's declarations come back as ivars (pinned by
/// `objc_file_members_tests.rs`, `zut_fork_bug_a_first_method_with_its_brace_on_its_line_reads_as_the_ivar_block`).
/// Each line goes through `objc_scan_line`, from the state before any class. An unreadable file declares nothing. The
/// fork keeps each file's tables in a per-context memo (`OBJC_MEMBER_TABLES`), a cache only: this reads the file on
/// every call.
pub(crate) fn objc_file_members(file_path: &str, ctx: &dyn ResolutionContext) -> HashMap<String, ObjcClassMembers> {
    let mut scan = ObjcMemberScan::default();
    for raw in file_lines(ctx, file_path).unwrap_or_default().iter() {
        objc_scan_line(&mut scan, raw);
    }
    scan.tables
}
