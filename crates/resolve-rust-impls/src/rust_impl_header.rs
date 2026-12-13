//! `RustImplHeader`: what an `impl Trait for Type` header says.

/// An `impl Trait<…> for Type<…>` header (the fork's `RustImplHeader`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RustImplHeader {
    /// The trait's name (`From<&'a Handle>` → `From`).
    pub trait_name: String,
    /// The type names its arguments write.
    pub trait_args: Vec<String>,
    /// The implementing type's name (`NonNull<Entry>` → `NonNull`).
    pub self_ty: String,
    /// The type names its arguments write (`Arc<Handle>` → `Handle`, `Pin<P>` → `P`).
    pub self_args: Vec<String>,
    /// The implementing type as written, path and arguments: `pubgrub::Range<Version>`.
    pub self_text: String,
    /// The impl's own type parameters (`impl<'a, P: DerefMut>` → `P`).
    pub params: Vec<String>,
}
