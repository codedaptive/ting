use super::sidecar_presence::SidecarPresence;
use ::tool_support::project::IndexedProject;

impl SidecarPresence for IndexedProject {
    fn sidecar_present(&self) -> bool {
        self.search_sidecar_present()
    }
}
