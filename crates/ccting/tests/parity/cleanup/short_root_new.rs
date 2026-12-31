//! Makes the short alias of a fixture root when the root's own path is too long.
use std::os::unix::fs::symlink;
use std::path::Path;

use super::ShortRoot;

impl ShortRoot {
    /// A symlink `s<n>` in the checkout root pointing at `root`, or None when `root` is `budget`
    /// bytes or less; `budget` is the longest root the caller's rows can hold (the shortest row less 2):
    /// done-6 and done-7 pass 80, done-9 74; an alias longer than the budget panics, naming it. The
    /// done-script tests make their run dirs as children of the work root (the scripts' state-socket
    /// length guards), so the work root must be shorter than the run dir it holds. The name carries no
    /// pid, to keep the alias short in a long checkout path; a name already taken moves `n` on.
    pub fn new(root: &Path, budget: usize) -> Option<ShortRoot> {
        if root.as_os_str().len() <= budget {
            return None;
        }
        let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let mut n = 0;
        loop {
            let path = checkout.join(format!("s{n}"));
            assert!(
                path.as_os_str().len() <= budget,
                "checkout path is too long for a short fixture alias within the {budget}-byte budget"
            );
            match symlink(root, &path) {
                Ok(()) => break Some(ShortRoot(path)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
                Err(error) => panic!("could not create {}: {error}", path.display()),
            }
        }
    }
}
