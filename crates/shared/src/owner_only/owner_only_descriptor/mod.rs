mod attributes;
mod drop;
mod for_folder;
mod from_sddl;
mod new;
#[cfg(test)]
mod new_tests;

use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;

pub struct OwnerOnlyDescriptor {
    attributes: SECURITY_ATTRIBUTES,
}
