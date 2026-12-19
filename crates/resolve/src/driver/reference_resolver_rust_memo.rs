use super::ReferenceResolver;
use crate::rust::RustMemo;

impl ReferenceResolver<'_> {
    pub(crate) fn rust_memo(&self) -> &RustMemo {
        &self.rust
    }
}
