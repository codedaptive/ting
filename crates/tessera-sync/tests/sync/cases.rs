//! Each row owns its tree, handles and cleanup guards. Keep independent fixtures running after
//! a failure, then report every failed input together.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Mutex;

type Row = (String, Box<dyn FnOnce() + Send>);

#[derive(Default)]
pub(crate) struct Cases {
    rows: Vec<Row>,
    failures: Vec<String>,
}

impl Cases {
    /// Queue a self-contained fixture for the feature's workers.
    pub(crate) fn check(&mut self, name: &str, check: impl FnOnce() + Send + 'static) {
        self.rows.push((name.to_owned(), Box::new(check)));
    }

    /// Borrowed tables can check their rows before the table's local data goes out of scope.
    pub(crate) fn check_now(&mut self, name: &str, check: impl FnOnce()) {
        if let Err(error) = catch_unwind(AssertUnwindSafe(check)) {
            let why = error.downcast_ref::<String>().map(String::as_str)
                .or_else(|| error.downcast_ref::<&str>().copied()).unwrap_or("panic");
            self.failures.push(format!("{name}: {why}"));
        }
    }

    /// cjin launches one harness test at a time. Bound the number of simultaneous trees and children.
    pub(crate) fn run(tables: &[fn(&mut Self)]) {
        let mut cases = Self::default();
        for table in tables {
            table(&mut cases);
        }
        let workers = cases.rows.len().min(6);
        let rows = Mutex::new(cases.rows.into_iter());
        std::thread::scope(|scope| {
            let mut handles = Vec::new();
            for _ in 0..workers {
                handles.push(scope.spawn(|| {
                    let mut worker = Self::default();
                    loop {
                        let row = rows.lock().unwrap().next();
                        let Some((name, check)) = row else { break };
                        worker.check_now(&name, check);
                    }
                    worker.failures
                }));
            }
            for handle in handles {
                cases.failures.extend(handle.join().unwrap());
            }
        });
        cases.failures.sort();
        assert!(cases.failures.is_empty(), "failed cases:\n{}", cases.failures.join("\n"));
    }
}
