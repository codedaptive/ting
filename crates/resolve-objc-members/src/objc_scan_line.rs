//! `objc_scan_line`: one line of an Objective-C file's member scan.

use std::sync::LazyLock;

use regex::Regex;

use crate::objc_class_head::objc_class_head;
use crate::objc_head_line::objc_head_line;
use crate::objc_ivar_line::objc_ivar_line;
use crate::objc_member_scan::ObjcMemberScan;
use crate::objc_property_line::objc_property_line;
use crate::objc_member_scan::ObjcScanState;
use crate::objc_synthesized::objc_synthesized;

/// Fork `/^\s*@end\b/` (name-matcher.ts:8536).
static END: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*@end(?-u:\b)").ok());

/// One line of the scan (fork name-matcher.ts:8524-8584), its `//` comment cut off. A class head starts a class (its
/// table kept across heads of the same class) and reads the rest of the line as the head's; `@end` ends it; a line
/// outside any class is passed over. While the head is open, `objc_head_line` says whether the line goes on with
/// it, opens the ivar block or ends it. Then an ivar block line goes to `objc_ivar_line`, an `@implementation`'s to
/// its `@synthesize`s, and an `@interface`'s to `objc_property_line`.
pub(crate) fn objc_scan_line(scan: &mut ObjcMemberScan, raw: &str) {
    let mut line = raw.find("//").map_or(raw, |cut| &raw[..cut]);
    let head = objc_class_head(line);
    if let Some((end, interface, class, category)) = head.clone() {
        scan.tables.entry(class.clone()).or_default();
        (scan.class, scan.in_interface, scan.category) = (Some(class), interface, category);
        (scan.state, scan.open, scan.property) = (ObjcScanState::Head, 0, None);
        line = &line[end..];
    } else if END.as_ref().is_some_and(|re| re.is_match(line)) {
        scan.class = None;
        return;
    }
    if scan.class.is_none() {
        return;
    }
    if scan.state == ObjcScanState::Head {
        match objc_head_line(line, head.is_some(), &mut scan.open) {
            None => return,
            Some(None) => scan.state = ObjcScanState::Body,
            Some(Some(brace)) => {
                (scan.state, scan.depth) = (ObjcScanState::Ivars, 0);
                line = &line[brace..];
            }
        }
    }
    match (scan.state, scan.in_interface) {
        (ObjcScanState::Ivars, _) => objc_ivar_line(scan, line),
        (_, true) => objc_property_line(scan, line),
        (_, false) => {
            let members = scan.class.as_deref().and_then(|class| scan.tables.get_mut(class));
            members.into_iter().for_each(|m| m.synthesized.extend(objc_synthesized(line)));
        }
    }
}
