use super::LeaseHolder;

pub trait ProcessProbe {
    fn is_alive(&self, holder: &LeaseHolder) -> bool;
}
