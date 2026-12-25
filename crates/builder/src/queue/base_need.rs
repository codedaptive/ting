use crate::registry::ProjectKind;

pub(crate) enum BaseNeed {
    Build(ProjectKind),
    Revision,
}
