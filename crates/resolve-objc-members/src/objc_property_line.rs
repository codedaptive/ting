//! `objc_property_line`: one body line of an Objective-C `@interface`.

use std::sync::LazyLock;
use regex::Regex;
use crate::objc_member_property::objc_member_property;
use crate::objc_member_scan::ObjcMemberScan;
use crate::objc_class_members::ObjcClassMembers;

/// Fork `/^\s*@property\b/` (name-matcher.ts:8577).
static PROPERTY: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*@property(?-u:\b)").ok());

/// An `@interface` body line (fork name-matcher.ts:8577-8584): a `@property` declaration is joined over its lines
/// (in `scan.property`) until a `;` or 400 UTF-16 units, then read; a category's property is marked as one (a class
/// extension's is not); the first declaration of a name stands. Any other line is passed over.
pub(crate) fn objc_property_line(scan: &mut ObjcMemberScan, line: &str) {
    let starts = PROPERTY.as_ref().is_some_and(|re| re.is_match(line));
    if scan.property.is_none() && !starts {
        return;
    }
    let joined = scan.property.take().map_or_else(|| line.to_string(), |so_far| format!("{so_far} {line}"));
    if !joined.contains(';') && joined.encode_utf16().count() < 400 {
        scan.property = Some(joined);
        return;
    }
    let in_category = scan.category.as_deref().is_some_and(|c| !c.is_empty());
    let members = scan.class.as_deref().and_then(|class| scan.tables.get_mut(class));
    if let (Some((name, class)), Some(members)) = (objc_member_property(&joined), members) {
        members.properties.entry(name).or_insert((class, in_category));
    }
}

/// A property's class, from the calling class up (fork `propertyType`, name-matcher.ts:8646-8654): `levels` holds
/// each class's tables, the calling class's first. With `own`, only a property the calling class declares and may
/// synthesize answers, never a category's.
pub(crate) fn objc_property_type(levels: &[Vec<ObjcClassMembers>], key: &str, own: bool) -> Option<String> {
    let searched = if own { &levels[..levels.len().min(1)] } else { levels };
    searched.iter().flatten().find_map(|t| {
        let (class, in_category) = t.properties.get(key)?;
        (!(own && *in_category)).then(|| class.clone())
    })
}
