use super::sidecar_presence::SidecarPresence;
use ::server_core::projects::StatusProject;

impl SidecarPresence for StatusProject {
    fn sidecar_present(&self) -> bool {
        self.search_sidecar.as_ref().is_some_and(|p| p.is_file())
    }
}
