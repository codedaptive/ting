//! Wait while a root is busy off the lock (teardown or collection); expiry reports retention without mutation.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::MutexGuard;
use std::time::{Duration, Instant};

use super::{guard_registry, GuardFixture};

pub fn guard_registry_ready(
    root: &Path,
) -> Result<MutexGuard<'static, BTreeMap<PathBuf, GuardFixture>>, String> {
    // Registry mutations have no production budget: this is only a fixture deadlock hang guard.
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
        if !fixtures
            .get(root)
            .is_some_and(|fixture| fixture.in_teardown)
        {
            return Ok(fixtures);
        }
        drop(fixtures);
        if Instant::now() >= deadline {
            let diagnostic = format!(
                "retained fixture {}: busy off the lock (teardown or collection) after 20 s hang guard",
                root.display()
            );
            // eprintln!, not a write to io::stderr(): only the print macros go through the test harness's output
            // capture. Under capture (the default) the line is held in this test's captured output, which libtest
            // prints when the test fails or with --show-output, so it never splits another test's result line; under
            // --nocapture it goes to the shared stderr. Under capture it cannot panic (std writes into the harness's
            // buffer and ignores the result); uncaptured, it panics only if the write to stderr fails.
            eprintln!("{diagnostic}");
            return Err(diagnostic);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
