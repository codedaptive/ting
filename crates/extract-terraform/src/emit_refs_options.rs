//! How a body's references are emitted.

#[derive(Default)]
pub(crate) struct EmitRefsOptions {
    /// Drop `:`-scoped module references: in moved, import, removed and assert blocks `module.a.aws_x.b` names a
    /// resource inside a module instance, never a module output.
    pub suppress_scoped: bool,
    /// Attributes directly in the body that are not walked: meta-arguments handled on their own.
    pub skip_top_attrs: &'static [&'static str],
}
