//! `ObjcSite::admits`.

use crate::is_objc_file_local_elsewhere::is_objc_file_local_elsewhere;
use crate::is_objc_self_send_target::is_objc_self_send_target;
use crate::objc_shape::ObjcShape;
use crate::objc_site::ObjcSite;
use ::shared::Node;
use ::shared::NodeKind;

impl ObjcSite<'_> {
    /// Whether the site lets `n` be what its name means: C call syntax never names a method, property or field; a
    /// message to `self` or `super` names a member of the sender's hierarchy (`is_objc_self_send_target`); and an
    /// Objective-C source file's own C types and globals are never another file's (`is_objc_file_local_elsewhere`).
    pub fn admits(&self, n: &Node) -> bool {
        let hierarchy = self.hierarchy.as_deref();
        let fits = match self.shape {
            Some(ObjcShape::CCall) => !matches!(
                n.kind,
                NodeKind::Method | NodeKind::Property | NodeKind::Field
            ),
            Some(ObjcShape::SelfSend) => {
                is_objc_self_send_target(n, hierarchy, &self.r.file_path, false)
            }
            Some(ObjcShape::SuperSend) => {
                is_objc_self_send_target(n, hierarchy, &self.r.file_path, true)
            }
            None => true,
        };
        fits && !is_objc_file_local_elsewhere(n, self.r)
    }
}
