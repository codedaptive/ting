//! `Severity`: how serious an extraction error is.

string_enum! {
    /// `error` or `warning`.
    pub enum Severity {
        Error => "error",
        Warning => "warning",
    }
}
