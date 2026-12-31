use super::from_sddl::from_sddl;
use super::OwnerOnlyDescriptor;
use crate::owner_only::{current_user_sid, owner_only_sddl};
use std::io;

impl OwnerOnlyDescriptor {
    pub fn new() -> io::Result<OwnerOnlyDescriptor> {
        from_sddl(&owner_only_sddl(&current_user_sid()?))
    }
}
