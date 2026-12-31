use super::{dacl_sddl, is_current_user, wide_name};
use std::path::Path;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::{GetNamedSecurityInfoW, SE_FILE_OBJECT};
use windows_sys::Win32::Security::{DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION};

pub fn path_owner_and_dacl(path: &Path) -> (bool, String) {
    let name = wide_name(path);
    let (mut owner, mut descriptor) = (null_mut(), null_mut());
    // SAFETY: name is NUL-terminated UTF-16 that outlives the call; the null out pointers are optional.
    let status = unsafe {
        GetNamedSecurityInfoW(
            name.as_ptr(),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            &mut owner,
            null_mut(),
            null_mut(),
            null_mut(),
            &mut descriptor,
        )
    };
    assert_eq!(status, 0, "GetNamedSecurityInfoW failed on {}", path.display());
    assert!(!owner.is_null(), "{} has an owner", path.display());
    // SAFETY: owner points into descriptor, which lives until it is freed below.
    let (owned_by_user, dacl) = unsafe { (is_current_user(owner), dacl_sddl(descriptor)) };
    // SAFETY: GetNamedSecurityInfoW allocated descriptor with LocalAlloc; it is freed once, here.
    unsafe { LocalFree(descriptor) };
    (owned_by_user, dacl)
}
