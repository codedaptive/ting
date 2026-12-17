// codechi:test zut
//! Existing path predicates run inside a single index read or resolver job. Keep the
//! declarations local to that call, even when a server thread serves multiple roots.

use std::cell::RefCell;
use std::collections::HashSet;
use std::marker::PhantomData;
use std::rc::Rc;

thread_local! {
    static DECLARED: RefCell<HashSet<String>> = RefCell::default();
}

/// A guard tied to the thread that entered the scope. Nested reads restore the outer
/// project's paths on return, including error returns and unwinding.
#[must_use]
pub struct DeclaredTests {
    previous: HashSet<String>,
    thread: PhantomData<Rc<()>>,
}

impl DeclaredTests {
    pub fn enter(paths: HashSet<String>) -> Self {
        Self { previous: DECLARED.replace(paths), thread: PhantomData }
    }
}

impl Drop for DeclaredTests {
    fn drop(&mut self) {
        DECLARED.set(std::mem::take(&mut self.previous));
    }
}

/// Keep impact output unchanged on indexes without any declarations.
pub fn mark_test_entry(path: &str) -> bool {
    DECLARED.with_borrow(|paths| !paths.is_empty()) && crate::is_test_path(path)
}

pub fn is_declared_test(path: &str) -> bool {
    DECLARED.with_borrow(|paths| paths.contains(path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::is_test_path;

    #[test]
    fn declarations_are_local_to_one_index_read() {
        let path = "src/check.rs";
        assert!(!is_test_path(path));
        {
            let _outer = DeclaredTests::enter([path.to_string()].into());
            assert!(is_test_path(path));
            {
                let _inner = DeclaredTests::enter(HashSet::new());
                assert!(!is_test_path(path));
                assert!(is_test_path("tests/check.rs"));
            }
            assert!(is_test_path(path));
        }
        assert!(!is_test_path(path));
    }
}
