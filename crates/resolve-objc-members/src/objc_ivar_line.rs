//! `objc_ivar_line`: one line of an Objective-C class's ivar block.

use crate::objc_member_ivars::objc_member_ivars;
use crate::objc_member_scan::ObjcMemberScan;
use crate::objc_member_scan::ObjcScanState;

/// A line of the ivar block (fork name-matcher.ts:8558-8567): its braces move the block's depth, and the block ends
/// where the depth comes back to zero; the ivars between its braces go to the class's public ivars only in a class's
/// own `@interface` (no category or extension), else to its own; the first declaration of a name stands.
pub(crate) fn objc_ivar_line(scan: &mut ObjcMemberScan, line: &str) {
    scan.depth += line.chars().map(|c| i64::from(c == '{') - i64::from(c == '}')).sum::<i64>();
    if scan.depth <= 0 {
        scan.state = ObjcScanState::Body;
    }
    let inner = line.find('{').map_or(line, |b| &line[b + 1..]);
    let inner = inner.find('}').map_or(inner, |b| &inner[..b]);
    let public = scan.in_interface && scan.category.is_none();
    let Some(members) = scan.class.as_deref().and_then(|class| scan.tables.get_mut(class)) else {
        return;
    };
    let ivars = if public { &mut members.ivars } else { &mut members.own_ivars };
    for (name, class) in objc_member_ivars(inner) {
        ivars.entry(name).or_insert(class);
    }
}
