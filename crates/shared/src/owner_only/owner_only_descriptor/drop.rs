use super::OwnerOnlyDescriptor;
use windows_sys::Win32::Foundation::LocalFree;

impl Drop for OwnerOnlyDescriptor {
    fn drop(&mut self) {
        // SAFETY: the conversion allocated the descriptor with LocalAlloc; it is freed once, here.
        unsafe { LocalFree(self.attributes.lpSecurityDescriptor) };
    }
}
