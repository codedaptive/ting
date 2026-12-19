use super::Fault;

pub trait FaultLog: Send + Sync {
    fn record(&self, fault: &Fault);
}
