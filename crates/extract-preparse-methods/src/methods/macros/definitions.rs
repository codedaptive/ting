/// The macro of `name` in effect at `offset`: its last `#define` before it, unless an `#undef` of it came between.
pub(crate) fn live_macro<'a>(macros: &[&'a CppMacro], undefs: &[(String, usize)], name: &str, offset: usize) -> Option<&'a CppMacro> {
    let mut found: Option<&CppMacro> = None;
    for &m in macros {
        if m.name == name && m.at < offset && found.is_none_or(|f| m.at > f.at) {
            found = Some(m);
        }
    }
    let found = found?;
    let undone = undefs.iter().any(|(u, at)| u == name && *at > found.at && *at < offset);
    (!undone).then_some(found)
}

/// An invocation of a macro in code, with its arguments as written.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MacroCall {
    /// The macro's name.
    pub(crate) name: String,
    /// The offset of the name.
    pub(crate) at: usize,
    /// The offset just past the `)` that closes the arguments.
    pub(crate) end: usize,
    /// Each argument's units, comments turned to a space, not trimmed.
    pub(crate) args: Vec<Vec<u16>>,
}

/// A function-like macro a file defines (not a variadic one: none defines a method in practice).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CppMacro {
    /// Its name.
    pub(crate) name: String,
    /// Its parameters, trimmed.
    pub(crate) params: Vec<String>,
    /// Its replacement text (UTF-16 units): continuations spliced, comments blanked.
    pub(crate) body: Vec<u16>,
    /// The offset of its `#`.
    pub(crate) at: usize,
}
