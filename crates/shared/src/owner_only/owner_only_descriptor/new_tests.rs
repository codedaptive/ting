use super::OwnerOnlyDescriptor;
use crate::owner_only::{current_user_sid, dacl_sddl, is_current_user};
use std::ptr::null_mut;
use windows_sys::Win32::Security::{GetSecurityDescriptorOwner, SECURITY_ATTRIBUTES};

mod integration {
    use super::*;

    #[test]
    fn zit_the_descriptor_is_owned_by_and_allows_only_the_current_user() {
        let descriptor = OwnerOnlyDescriptor::new().unwrap();
        let attributes = descriptor.attributes();
        assert_eq!(attributes.nLength, size_of::<SECURITY_ATTRIBUTES>() as u32);
        assert_eq!(attributes.bInheritHandle, 0, "not inheritable");
        let sid = current_user_sid().unwrap();
        // SAFETY: the descriptor is valid while descriptor lives.
        let dacl = unsafe { dacl_sddl(attributes.lpSecurityDescriptor) };
        assert_eq!(dacl, format!("D:P(A;;GA;;;{sid})"));
        let (mut owner, mut defaulted) = (null_mut(), 0);
        // SAFETY: the descriptor is valid while descriptor lives; owner points into it.
        let ok = unsafe {
            GetSecurityDescriptorOwner(attributes.lpSecurityDescriptor, &mut owner, &mut defaulted)
        };
        assert_ne!(ok, 0, "GetSecurityDescriptorOwner failed");
        assert!(!owner.is_null(), "the descriptor names an owner");
        assert!(
            // SAFETY: owner points into the descriptor, which descriptor keeps alive.
            unsafe { is_current_user(owner) },
            "the owner is not the current user, {sid}"
        );
    }
}
