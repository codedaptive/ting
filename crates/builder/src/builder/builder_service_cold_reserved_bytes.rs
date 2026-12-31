use super::BuilderService;

impl BuilderService {
    pub fn cold_reserved_bytes(&self) -> u64 {
        self.shared.cold_reservations.total()
    }
}
