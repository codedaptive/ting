//! `Lexer`: the state of `blank_dart_literals`'s scan.

/// The scan's state: the string being read (its quote), whether it is raw, and the strings an interpolation was
/// opened from, innermost last, each with the brace depth inside its interpolation.
pub(crate) struct Lexer<'a> {
    pub(crate) source: &'a str,
    pub(crate) out: Vec<u8>,
    pub(crate) quote: Option<&'static [u8]>,
    pub(crate) raw: bool,
    pub(crate) suspended: Vec<(&'static [u8], usize)>,
}
