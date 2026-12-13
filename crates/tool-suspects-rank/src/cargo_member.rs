//! `CargoMember`: one Cargo workspace member (fork `CargoMember`).

/// A member's directory (no leading `./`, `""` for the root) and its crate name (`-` written as `_`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CargoMember {
    pub(crate) dir: String,
    pub(crate) name: String,
}
