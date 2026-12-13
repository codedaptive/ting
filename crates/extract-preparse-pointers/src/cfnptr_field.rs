//! `CfnptrField`: one struct field the cfnptr sweep parsed.

/// A struct field declaration, parsed for structure only (upstream's `CfnptrField`, the kernel's `RawField`): its
/// name (empty when the declaration names none), its index among the struct's fields, whether it is declared as a
/// function pointer (`(*name)(...)`), and its declared type text (empty for a function-pointer field).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CfnptrField {
    pub name: String,
    pub index: u32,
    pub ptr: bool,
    pub ty: String,
}
