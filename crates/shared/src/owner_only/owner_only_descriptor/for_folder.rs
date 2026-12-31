use super::from_sddl::from_sddl;
use super::OwnerOnlyDescriptor;
use crate::owner_only::{current_user_sid, owner_only_folder_sddl};
use std::io;

impl OwnerOnlyDescriptor {
    pub fn for_folder() -> io::Result<OwnerOnlyDescriptor> {
        from_sddl(&owner_only_folder_sddl(&current_user_sid()?))
    }
}
