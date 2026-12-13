//! `RustTypeRead`: receiver type and the wrappers lookup passes through.

use crate::rust_type_kind::RustTypeKind;
use crate::rust_written_type::RustWrittenType;

#[derive(Debug, Clone)]
pub struct RustTypeRead {
    pub kind: RustTypeKind,
    pub wrappers: Vec<String>,
    pub by_ref: bool,
    pub written: RustWrittenType,
}
