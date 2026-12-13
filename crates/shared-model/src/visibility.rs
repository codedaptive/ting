//! `Visibility`: a symbol's visibility modifier.

string_enum! {
    /// `public`, `private`, `protected` or `internal`.
    pub enum Visibility {
        Public => "public",
        Private => "private",
        Protected => "protected",
        Internal => "internal",
    }
}
