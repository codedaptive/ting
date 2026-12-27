// codechi:test zit
#![cfg(unix)]

use std::fs;
use std::os::fd::AsRawFd;

use super::open_source::open_source;

#[cfg(test)]
mod integration {
    use super::*;

    #[test]
    fn open_source_sets_o_nonblock() {
        let dir = std::env::temp_dir().join(format!("tessera-open-source-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("source.ts");
        fs::write(&path, b"source").unwrap();
        let file = open_source(&path).unwrap();
        // SAFETY: file owns a live descriptor and F_GETFL takes no additional argument.
        let flags = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_GETFL) };
        assert_ne!(flags, -1, "F_GETFL failed: {}", std::io::Error::last_os_error());
        assert_ne!(flags & libc::O_NONBLOCK, 0);
        fs::remove_dir_all(dir).unwrap();
    }
}
