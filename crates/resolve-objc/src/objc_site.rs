//! `ObjcSite`: what an Objective-C reference's site lets a by-name candidate be.

use crate::objc_shape::ObjcShape;
use resolve_base_model::types::UnresolvedRef;

/// An Objective-C reference's site, read once for every candidate of its name (the Objective-C filters of the fork's
/// `matchByExactName`). Built by `ObjcSite::read`; asked with `ObjcSite::admits`.
pub struct ObjcSite<'r> {
    pub(crate) r: &'r UnresolvedRef,
    pub(crate) shape: Option<ObjcShape>,
    pub(crate) hierarchy: Option<Vec<String>>,
}
