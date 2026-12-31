use std::sync::mpsc;

use super::IndexProgress;

pub(super) fn scan_beside<T>(
    scan: impl FnOnce(&mut dyn FnMut(&IndexProgress)) -> Vec<String> + Send,
    beside: impl FnOnce() -> T,
    progress: &mut dyn FnMut(&IndexProgress),
) -> (Vec<String>, T) {
    std::thread::scope(|scope| {
        let (report, reports) = mpsc::channel::<IndexProgress>();
        let scanning = scope.spawn(move || {
            let mut forward = |found: &IndexProgress| {
                let _ = report.send(found.clone());
            };
            scan(&mut forward)
        });
        let value = beside();
        while let Ok(found) = reports.recv() {
            progress(&found);
        }
        let paths = scanning
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
        (paths, value)
    })
}
