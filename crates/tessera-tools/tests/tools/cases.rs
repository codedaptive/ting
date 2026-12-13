//! Run every row, even after an assertion fails. Keep names beside the inputs and report
//! the failures in table order, including when independent fixtures run concurrently.
use std::panic::{catch_unwind, UnwindSafe};

struct Case {
    name: &'static str,
    run: Box<dyn FnOnce() + Send + UnwindSafe>,
}

impl Case {
    fn failure(self) -> Option<String> {
        let error = catch_unwind(self.run).err()?;
        let message = error.downcast_ref::<String>().map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap_or("non-string panic");
        Some(format!("{}: {message}", self.name))
    }
}

#[derive(Default)]
pub(crate) struct Cases(Vec<Case>);

impl Cases {
    pub(crate) fn check(&mut self, name: &'static str, run: impl FnOnce() + Send + UnwindSafe + 'static) {
        self.0.push(Case { name, run: Box::new(run) });
    }

    /// Use bounded workers only for tables of independent, expensive repositories.
    pub(crate) fn finish(self, workers: usize) {
        let mut failures: Vec<_> = if workers == 1 {
            self.0.into_iter().enumerate().filter_map(|(i, row)| Some((i, row.failure()?))).collect()
        } else {
            let queue = std::sync::Mutex::new(self.0.into_iter().enumerate());
            std::thread::scope(|scope| {
                let mut handles = Vec::new();
                for _ in 0..workers {
                    handles.push(scope.spawn(|| {
                        let mut failed = Vec::new();
                        loop {
                            let next = queue.lock().unwrap().next();
                            let Some((i, row)) = next else { break };
                            if let Some(message) = row.failure() {
                                failed.push((i, message));
                            }
                        }
                        failed
                    }));
                }
                handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
            })
        };
        failures.sort_by_key(|(i, _)| *i);
        let messages: Vec<_> = failures.into_iter().map(|(_, message)| message).collect();
        assert!(messages.is_empty(), "{} cases failed:\n{}", messages.len(), messages.join("\n"));
    }
}

/// A table of inputs for a shared check. The check's signature supplies the type of each column,
/// including slices of different lengths. Each row constructs its own fixture inside the panic boundary.
macro_rules! rows {
    ($cases:ident, $check:ident; $($name:ident: ($($arg:expr),* $(,)?)),+ $(,)?) => {
        $($cases.check(concat!(module_path!(), "::", stringify!($name)), || $check($($arg),*));)+
    };
}

/// Scenarios that need different setup or assertions still report independently within the feature.
macro_rules! scenarios {
    ($cases:ident; $($(#[$attr:meta])* $name:ident),+ $(,)?) => {
        $(
            $(#[$attr])*
            $cases.check(concat!(module_path!(), "::", stringify!($name)), $name);
        )+
    };
}
