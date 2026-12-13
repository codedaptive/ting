//! `DartValue`: what a Dart chain evaluates to.

/// What a Dart chain evaluates to (fork `DartValue`, `name-matcher.ts:5446`): an instance of `type_name`, or
/// (`is_static`) the type itself, before a static member. `via_super` marks a `super.` head, whose members are looked
/// up past the type's own; `owner` is the file declaring the type when the chain says which (`p.Box` names the one
/// the import prefix `p` brings in).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct DartValue {
    pub(crate) type_name: String,
    pub(crate) is_static: bool,
    pub(crate) via_super: bool,
    pub(crate) owner: Option<String>,
}
