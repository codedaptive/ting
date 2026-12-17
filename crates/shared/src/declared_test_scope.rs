use std::cell::RefCell;
use std::collections::HashSet;
use std::marker::PhantomData;
use std::rc::Rc;

thread_local! {
    static DECLARED: RefCell<HashSet<String>> = RefCell::default();
}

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

pub fn mark_test_entry(path: &str) -> bool {
    DECLARED.with_borrow(|paths| !paths.is_empty()) && crate::is_test_path(path)
}

pub fn is_declared_test(path: &str) -> bool {
    DECLARED.with_borrow(|paths| paths.contains(path))
}
