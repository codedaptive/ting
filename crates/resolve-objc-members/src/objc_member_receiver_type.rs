//! `objc_member_receiver_type`: an Objective-C receiver's class when it is a member of the class around the call.

use crate::objc_class_files::objc_class_files;
use crate::objc_class_members::ObjcClassMembers;
use crate::objc_file_members::objc_file_members;
use crate::objc_hierarchy_at::objc_hierarchy_at;
use crate::objc_ivar_type::objc_ivar_type;
use crate::objc_property_line::objc_property_type;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::NodeKind;

/// Fork `/^[A-Za-z_]\w*$/` (name-matcher.ts:8632), `\w` ASCII as in JavaScript.
fn is_identifier(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// The class an Objective-C receiver is declared as when it is an instance variable of the class around the call, or
/// a property read through `self.` (fork `objcMemberReceiverType`, name-matcher.ts:8618-8667): ObjFW's
/// `[_headers mutableCopy]` on an `OFDictionary *_headers;` ivar, the ivar a property synthesizes (`_name`, or the one
/// `@synthesize` names), or `[self.cookies mutableCopy]` on an `OFArray` property. The classes are the calling one and
/// those it inherits from (`objc_hierarchy_at`), each read in the files `objc_class_files` gives; a class it inherits
/// from lends the ivars its `@interface` declares and its properties, and only the calling class lends its own
/// (extension and `@implementation`) ivars and its `@synthesize`s. A capitalized bare name is a class, not an ivar;
/// `self.name` needs an Objective-C property node of that name; a bare name is never a property's (`arcs` in
/// `initWithArcs:` is the parameter, which the local reader types first). `self.name` is read by `objc_property_type`,
/// a bare name by `objc_ivar_type`. `None` when nothing declares it, or outside any class.
pub fn objc_member_receiver_type(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let (via_self, name) = match receiver.strip_prefix("self.") {
        Some(name) => (true, name),
        None => (false, receiver),
    };
    if !is_identifier(name) || matches!(name, "self" | "super") {
        return None;
    }
    let shut = if via_self {
        !ctx.get_nodes_by_name(name)
            .iter()
            .any(|n| n.kind == NodeKind::Property && n.language == Language::Objc)
    } else {
        name.starts_with(|c: char| c.is_ascii_uppercase())
    };
    if shut {
        return None;
    }
    let levels: Vec<Vec<ObjcClassMembers>> = objc_hierarchy_at(r, ctx)?
        .iter()
        .map(|class| {
            objc_class_files(class, r, ctx)
                .iter()
                .filter_map(|file| objc_file_members(file, ctx).remove(class))
                .collect()
        })
        .collect();
    if via_self {
        objc_property_type(&levels, name, false)
    } else {
        objc_ivar_type(&levels, name)
    }
}
