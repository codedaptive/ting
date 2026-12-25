use super::is_current_user;
use std::io;
use std::iter::once;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Security::Authentication::Identity::{GetUserNameExW, NameSamCompatible};
use windows_sys::Win32::Security::LookupAccountNameW;

fn sam_user_name() -> String {
    let mut len = 0;
    // SAFETY: a null buffer of length 0 asks only for the length, written to len.
    unsafe { GetUserNameExW(NameSamCompatible, null_mut(), &mut len) };
    let mut name = vec![0u16; len as usize];
    // SAFETY: name is writable for len units and outlives the call.
    let got = unsafe { GetUserNameExW(NameSamCompatible, name.as_mut_ptr(), &mut len) };
    assert!(got, "{}", io::Error::last_os_error());
    String::from_utf16_lossy(&name[..len as usize])
}

fn sid_by_name(name: &str) -> Vec<u32> {
    let wide: Vec<u16> = name.encode_utf16().chain(once(0)).collect();
    let (mut sid_bytes, mut domain_len, mut kind) = (0, 0, 0);
    // SAFETY: wide is NUL-terminated and outlives the call; null buffers of size 0 ask only for the sizes.
    unsafe {
        LookupAccountNameW(
            null(),
            wide.as_ptr(),
            null_mut(),
            &mut sid_bytes,
            null_mut(),
            &mut domain_len,
            &mut kind,
        )
    };
    let mut sid = vec![0u32; (sid_bytes as usize).div_ceil(4)];
    let mut domain = vec![0u16; domain_len as usize];
    // SAFETY: sid is writable for sid_bytes bytes and domain for domain_len units; both outlive the call.
    let found = unsafe {
        LookupAccountNameW(
            null(),
            wide.as_ptr(),
            sid.as_mut_ptr().cast(),
            &mut sid_bytes,
            domain.as_mut_ptr(),
            &mut domain_len,
            &mut kind,
        )
    };
    assert_ne!(found, 0, "{name}: {}", io::Error::last_os_error());
    sid
}

mod integration {
    use super::*;

    #[test]
    fn zit_the_sid_is_the_sid_of_the_user_the_process_runs_as() {
        let name = sam_user_name();
        let mut by_name = sid_by_name(&name);
        assert!(
            // SAFETY: by_name holds the SID LookupAccountNameW wrote and lives for the call.
            unsafe { is_current_user(by_name.as_mut_ptr().cast()) },
            "current_user_sid is not the SID of {name}"
        );
    }
}
