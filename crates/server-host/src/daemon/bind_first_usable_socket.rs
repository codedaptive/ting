use crate::local_ipc::LocalListener;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub fn bind_first_usable_socket(
    candidates: &[PathBuf],
) -> std::io::Result<(LocalListener, PathBuf)> {
    let mut last = std::io::Error::new(ErrorKind::NotFound, "no socket candidates to bind");
    for (i, path) in candidates.iter().enumerate() {
        #[cfg(unix)]
        match crate::local_ipc::LocalStream::connect(path) {
            Ok(_) => return Err(ErrorKind::AddrInUse.into()),
            Err(e) if e.kind() == ErrorKind::ConnectionRefused || e.raw_os_error() == Some(libc::ENOTSOCK) => {
                use std::os::unix::fs::FileTypeExt;
                if std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_socket()) {
                    let _ = std::fs::remove_file(path);
                } else {
                    if let Some(next) = candidates.get(i + 1) {
                        relocating(path, next, &e);
                    }
                    last = e;
                    continue;
                }
            }
            Err(_) => {}
        }
        match LocalListener::bind(path) {
            Ok(listener) => {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
                }
                return Ok((listener, path.clone()));
            }
            Err(e) if e.kind() == ErrorKind::AddrInUse => return Err(e),
            Err(e) => {
                if let Some(next) = candidates.get(i + 1) {
                    relocating(path, next, &e);
                }
                last = e;
            }
        }
    }
    Err(last)
}

fn relocating(from: &Path, to: &Path, why: &std::io::Error) {
    eprintln!(
        "[Ting daemon] Socket {} unusable ({why}); relocating to {}.",
        from.display(),
        to.display()
    );
}
