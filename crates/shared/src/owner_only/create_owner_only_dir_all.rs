#[cfg(windows)]
use super::{wide_name, OwnerOnlyDescriptor};
use std::io;
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::Path;
#[cfg(windows)]
use windows_sys::Win32::Foundation::ERROR_ALREADY_EXISTS;
#[cfg(windows)]
use windows_sys::Win32::Storage::FileSystem::CreateDirectoryW;

pub fn create_owner_only_dir_all(path: &Path) -> io::Result<()> {
    let missing: Vec<&Path> = path
        .ancestors()
        .take_while(|dir| dir.parent().is_some() && !dir.is_dir())
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    #[cfg(windows)]
    let descriptor = OwnerOnlyDescriptor::for_folder()?;
    #[cfg(windows)]
    let create_one = |dir: &Path| create_one(dir, &descriptor);
    missing.into_iter().rev().try_for_each(create_one)
}

#[cfg(unix)]
fn create_one(dir: &Path) -> io::Result<()> {
    match std::fs::DirBuilder::new().mode(0o700).create(dir) {
        Ok(()) => std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700)),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists && dir.is_dir() => Ok(()),
        Err(error) => Err(error),
    }
}

#[cfg(windows)]
fn create_one(dir: &Path, descriptor: &OwnerOnlyDescriptor) -> io::Result<()> {
    let name = wide_name(dir);
    // SAFETY: name is NUL-terminated UTF-16; name and descriptor's attributes both outlive the call.
    if unsafe { CreateDirectoryW(name.as_ptr(), descriptor.attributes()) } != 0 {
        return Ok(());
    }
    let error = io::Error::last_os_error();
    if error.raw_os_error() == Some(ERROR_ALREADY_EXISTS as i32) && dir.is_dir() {
        return Ok(());
    }
    Err(error)
}
