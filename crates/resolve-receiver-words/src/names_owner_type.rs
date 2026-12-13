//! `names_owner_type`: is a receiver's last segment the name of a method's owner?

use crate::flat_word::flat_word;
use shared_model::Node;

/// Whether the receiver's last `.` segment is the name of `method`'s owner (the qualified name's segment before the
/// method), case and a trailing number aside (fork `namesOwnerType`): `cbsecurity` names a CBSecurity. False for a
/// method with no owner.
pub(crate) fn names_owner_type(receiver: &str, method: &Node) -> bool {
    let Some((owner_path, _)) = method.qualified_name.rsplit_once("::") else {
        return false;
    };
    let owner = owner_path.rsplit("::").next().unwrap_or(owner_path);
    let owner = owner.rsplit('.').next().unwrap_or(owner);
    let last = receiver.rsplit('.').next().unwrap_or(receiver);
    flat_word(last) == flat_word(owner)
}
