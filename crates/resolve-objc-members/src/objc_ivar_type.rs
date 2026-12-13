//! `objc_ivar_type`: a bare receiver's class as an instance variable up an Objective-C class hierarchy.

use crate::objc_class_members::ObjcClassMembers;
use crate::objc_property_line::objc_property_type;

/// The class the instance variable `name` is declared as (fork name-matcher.ts:8656-8666), `levels` holding each
/// class's tables, the calling class's first: from the calling class up, an ivar a class's `@interface` declares
/// (and, for the calling class only, one its extension or `@implementation` declares); at the calling class, past
/// its ivars, the ivar a property synthesizes: one an `@synthesize` names takes that property's class from any
/// level, and an `_name` the class's own non-category property `name`'s. `None` when nothing declares it.
pub(crate) fn objc_ivar_type(levels: &[Vec<ObjcClassMembers>], name: &str) -> Option<String> {
    for (i, level) in levels.iter().enumerate() {
        let ivar = level.iter().find_map(|t| t.ivars.get(name).or_else(|| t.own_ivars.get(name).filter(|_| i == 0)));
        if let Some(class) = ivar {
            return Some(class.clone());
        }
        if i > 0 {
            continue;
        }
        let synthesized = level.iter().find_map(|t| t.synthesized.get(name));
        let class = match (synthesized, name.strip_prefix('_')) {
            (Some(property), _) => objc_property_type(levels, property, false),
            (None, Some(property)) => objc_property_type(levels, property, true),
            (None, None) => None,
        };
        if class.is_some() {
            return class;
        }
    }
    None
}
