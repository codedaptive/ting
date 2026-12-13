//! Unknown interface members are not absence; an opaque protocol must not lose a real dispatch announcement.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum MemberDeclaration {
    Declared,
    Absent,
    Unknown,
}
