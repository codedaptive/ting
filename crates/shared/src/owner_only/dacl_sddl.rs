use std::io;
use std::ptr::{null_mut, slice_from_raw_parts};
use windows_sys::core::PWSTR;
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::{DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR};

pub unsafe fn dacl_sddl(descriptor: PSECURITY_DESCRIPTOR) -> String {
    let mut wide: PWSTR = null_mut();
    // SAFETY: descriptor is valid for the call; a null length pointer is allowed.
    let converted = unsafe {
        ConvertSecurityDescriptorToStringSecurityDescriptorW(
            descriptor,
            SDDL_REVISION_1,
            DACL_SECURITY_INFORMATION,
            &mut wide,
            null_mut(),
        )
    };
    assert_ne!(converted, 0, "{}", io::Error::last_os_error());
    // SAFETY: wide is NUL-terminated and is read before it is freed.
    let text = unsafe {
        let len = (0..).take_while(|&i| *wide.add(i) != 0).count();
        String::from_utf16_lossy(&*slice_from_raw_parts(wide, len))
    };
    // SAFETY: the conversion allocated wide with LocalAlloc; it is freed once, here.
    unsafe { LocalFree(wide.cast()) };
    text
}
