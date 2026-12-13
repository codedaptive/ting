//! `ObjcClassMembers`: what one file declares of an Objective-C class.

use std::collections::HashMap;

/// What one file declares of an Objective-C class (fork `ObjcClassMembers`, name-matcher.ts:8464-8475): each map is
/// keyed by the member's name.
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct ObjcClassMembers {
    /// Instance variables of a class's own `@interface` ivar block, which subclasses see: name to class.
    pub(crate) ivars: HashMap<String, String>,
    /// Instance variables of a class extension's, a category's or an `@implementation`'s ivar block, which
    /// subclasses don't see: name to class.
    pub(crate) own_ivars: HashMap<String, String>,
    /// Properties: name to (class, declared in a named category). A category's property can't be synthesized.
    pub(crate) properties: HashMap<String, (String, bool)>,
    /// What each `@synthesize` names: the ivar to the property it backs.
    pub(crate) synthesized: HashMap<String, String>,
}
