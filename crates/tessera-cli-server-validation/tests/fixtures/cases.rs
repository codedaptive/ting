//! Run each named row even if an earlier one panics. Unwind the row first
//! so its temporary directories, processes and locks are released.
use std::panic::{catch_unwind, RefUnwindSafe, UnwindSafe};

pub(crate) fn attempt<T>(case: impl FnOnce() -> T + UnwindSafe) -> Result<T, String> {
    catch_unwind(case).map_err(|error| {
        error.downcast_ref::<String>().map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap_or("non-string panic")
            .to_owned()
    })
}

pub(crate) fn table<T: RefUnwindSafe>(rows: &[(&str, T)], check: impl Fn(&str, &T) + RefUnwindSafe) {
    let mut failures = Vec::new();
    for (name, row) in rows {
        if let Err(reason) = attempt(|| check(name, row)) {
            failures.push(format!("{name}: {reason}"));
        }
    }
    assert!(failures.is_empty(), "{} failed cases:\n{}", failures.len(), failures.join("\n"));
}

pub(crate) fn run(cases: &[(&str, fn())]) {
    table(cases, |_, case| case());
}

/// Use each scenario's path as its label so a rename cannot stale the report.
macro_rules! check_cases {
    ($($(#[$attr:meta])* $scenario:path),+ $(,)?) => {
        crate::cases::run(&[$($(#[$attr])* (stringify!($scenario), $scenario)),+])
    };
}
