//! `CppUsingMemo::usings`.

use std::rc::Rc;

use resolve_cpp_syntax::CppUsing;
use crate::cpp_using_memo::CppUsingMemo;
use resolve_cpp_syntax::cpp_usings_in;
use resolve_base_model::context::ResolutionContext;

impl CppUsingMemo {
    /// `cpp_usings_in(file, ctx)`, read on the first ask for `file` and kept.
    pub fn usings(&self, file: &str, ctx: &dyn ResolutionContext) -> Rc<[CppUsing]> {
        if let Some(hit) = self.records.borrow().get(file) {
            return Rc::clone(hit);
        }
        let found: Rc<[CppUsing]> = cpp_usings_in(file, ctx).into();
        self.records.borrow_mut().insert(file.to_owned(), Rc::clone(&found));
        found
    }
}
