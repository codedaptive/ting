//! A scenario may build a fresh database or use an in-memory fixture. Keep its assertions
//! together and run the next row even when one fails.

use std::panic::catch_unwind;
use std::sync::Mutex;
use std::thread;

pub type Case = (&'static str, fn());

/// The original test harness ran independent fixtures concurrently. Bound the number of
/// open stores and give each worker another row as soon as it finishes the previous one.
pub fn run(tables: &[&[Case]]) {
    let rows = Mutex::new(tables.iter().copied().flatten());
    let failures = Mutex::new(Vec::new());
    let count = tables.iter().map(|table| table.len()).sum::<usize>();
    assert_ne!(count, 0, "empty case table");
    thread::scope(|scope| {
        for _ in 0..count.min(6) {
            scope.spawn(|| loop {
                let next = rows.lock().unwrap().next();
                let Some(&(name, check)) = next else { break };
                if let Err(payload) = catch_unwind(check) {
                    let message = payload
                        .downcast_ref::<String>()
                        .map(String::as_str)
                        .or_else(|| payload.downcast_ref::<&str>().copied())
                        .unwrap_or("non-string panic");
                    failures.lock().unwrap().push(format!("{name}: {message}"));
                }
            });
        }
    });
    let mut failures = failures.into_inner().unwrap();
    failures.sort();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A named set of queries with ordered string answers, including empty results.
macro_rules! answers {
    ($name:literal; $($query:expr => $expected:expr,)+) => {
        ($name, || {
            $(
                let expected: &[&str] = &$expected;
                assert_eq!($query, expected, "{}", stringify!($query));
            )+
        })
    };
}

/// Build the whole fixture for each case. Decoy declarations in other files matter.
macro_rules! graph_case {
    ($name:literal, $files:expr; $($method:ident($($arg:expr),*) => $expected:expr,)+) => {
        ($name, || {
            let graph = Graph::index($files);
            $(
                let expected: &[&str] = &$expected;
                assert_eq!(graph.$method($($arg),*), expected, "{}", stringify!($method($($arg),*)));
            )+
        })
    };
}
