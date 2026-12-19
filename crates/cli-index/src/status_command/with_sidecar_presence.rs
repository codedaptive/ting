use super::sidecar_presence::SidecarPresence;
use super::status_facts::StatusFacts;

pub(crate) fn with_sidecar_presence<P: SidecarPresence + ?Sized>(facts: StatusFacts, project: &P) -> StatusFacts {
    StatusFacts { search_sidecar_present: project.sidecar_present(), ..facts }
}
