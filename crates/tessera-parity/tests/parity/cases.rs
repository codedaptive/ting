//! Run all the rows of a feature, including the ones after a failed assertion.
//! Pure cases share a thread. Independent process fixtures can overlap their waits.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Mutex;

pub type Case = (&'static str, fn());

/// Cases with different setup and assertions keep a function per row. The
/// identifier doubles as its diagnostic name, including for one-row modules.
macro_rules! case_table {
    ($($(#[$attr:meta])* $case:ident,)+) => {
        pub(crate) const CASES: &[$crate::cases::Case] = &[
            $($(#[$attr])* (stringify!($case), $case),)+
        ];
    };
}

pub fn run(workers: usize, tables: &[&[Case]]) {
    check(workers, tables.iter().flat_map(|t| t.iter().copied()), |case| case());
}

/// Each row owns its input. Catch at the row boundary so fixture guards have
/// already unwound when the next row starts. Report names in table order.
pub fn check<N: Send + std::fmt::Display, T: Send>(
    workers: usize,
    rows: impl IntoIterator<Item = (N, T)>,
    verify: impl Fn(T) + Sync,
) {
    let mut rows = rows.into_iter().enumerate().collect::<Vec<_>>();
    assert!(!rows.is_empty(), "empty parity table");
    let count = rows.len();
    rows.reverse();
    let pending = Mutex::new(rows);
    let failures = Mutex::new(Vec::new());
    let worker = || loop {
        let row = pending.lock().unwrap().pop();
        let Some((index, (name, input))) = row else { break };
        if let Err(error) = catch_unwind(AssertUnwindSafe(|| verify(input))) {
            let reason = error.downcast_ref::<String>().map(String::as_str)
                .or_else(|| error.downcast_ref::<&str>().copied()).unwrap_or("panic");
            failures.lock().unwrap().push((index, format!("{name}: {reason}")));
        }
    };
    std::thread::scope(|scope| {
        for _ in 1..workers.min(count) {
            scope.spawn(worker);
        }
        worker();
    });
    let mut failures = failures.into_inner().unwrap();
    failures.sort_by_key(|row| row.0);
    let messages: Vec<_> = failures.into_iter().map(|(_, message)| message).collect();
    assert!(messages.is_empty(), "{} of {count} cases failed:\n{}", messages.len(), messages.join("\n"));
}

/// The external drives need exact, ignored libtest entry points. Jin 2 requires
/// every discovered test to run, so only the drive configuration lists them.
/// Both configurations compile the same function and check the same path.
macro_rules! harness_step {
    ($name:ident, $reason:literal) => {
        pub(crate) const STEP: (&str, fn()) =
            (concat!(module_path!(), "::", stringify!($name)), drive_step);

        #[cfg(feature = "harness")]
        #[test]
        #[ignore = $reason]
        fn $name() {
            drive_step();
        }
    };
}
