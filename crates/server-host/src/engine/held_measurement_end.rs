use std::sync::atomic::AtomicBool;
use std::sync::{mpsc, Arc};

pub(crate) struct HeldMeasurementEnd {
    pub(super) entered: mpsc::Receiver<()>,
    pub(super) release: mpsc::Sender<()>,
    pub(super) ended: Arc<AtomicBool>,
}
