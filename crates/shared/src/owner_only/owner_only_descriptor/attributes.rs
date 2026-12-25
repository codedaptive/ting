use super::OwnerOnlyDescriptor;
use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;

impl OwnerOnlyDescriptor {
    pub fn attributes(&self) -> &SECURITY_ATTRIBUTES {
        &self.attributes
    }
}
