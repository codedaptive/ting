//! The entry stays marked while its exclusive local owner observes off-lock. Catching a panic borrows that owner,
//! so every unfinished handle returns to the registry before another user can enter or resources can be released.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

use super::{
    guard_registry, guard_stop, GuardEvent, GuardFixture, GuardObservationController, GuardReport,
};

pub fn guard_teardown_with(
    root: &Path,
    remove: bool,
    script: Option<&mut GuardObservationController>,
) -> GuardReport {
    let mut local = {
        let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
        let fixture = fixtures.entry(root.to_path_buf()).or_default();
        if fixture.in_teardown {
            // A concurrent teardown or collection retains ownership; report without changing the entry or owner.
            return GuardReport {
                events: fixture.events.clone(),
                diagnostic: Some(format!("retained fixture {}: teardown in progress", root.display())),
            };
        }
        let mut local = std::mem::take(fixture);
        // Inspectors return into these slots under the lock, including while observation owns the other handles.
        fixture.inspections = std::mem::take(&mut local.inspections);
        fixture.in_teardown = true;
        local
    };
    let hook = local.before_observe.take();
    let result = catch_unwind(AssertUnwindSafe(|| {
        if let Some(hook) = hook {
            hook();
        }
        guard_stop(root, &mut local, script)?;
        if remove {
            remove_root(root, &mut local)?;
        }
        Ok(())
    }))
    .unwrap_or_else(|_| Err("observation panicked; ownership retained".to_string()));
    let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
    // Restore the whole local owner, including caught handles, before clearing the mark or publishing completion.
    local.in_teardown = true;
    let fixture = fixtures.entry(root.to_path_buf()).or_default();
    // A caught hook or expired inspector wait must retain even the slots still owned by off-lock ps calls.
    local.inspections = std::mem::take(&mut fixture.inspections);
    *fixture = local;
    let diagnostic = result.err().map(|why| {
        let text = format!("retained fixture {}: {why}", root.display());
        fixture.events.push(GuardEvent::Retained(root.to_path_buf(), text.clone()));
        // eprintln!, not a write to io::stderr(): only the print macros go through the test harness's output capture.
        // Under capture (the default) the line is held in this test's captured output, which libtest prints when the
        // test fails or with --show-output, so it never splits another test's result line; under --nocapture it goes
        // to the shared stderr. It also prints while a panic unwinds. Under capture it cannot panic (std writes into
        // the harness's buffer and ignores the result). Uncaptured, it panics only if stderr is closed or broken, and
        // here in Drop during an unwind that aborts the run; a test run's stderr is the runner's pipe or a terminal,
        // so that is not expected.
        eprintln!("{text}");
        text
    });
    let report = GuardReport {
        events: fixture.events.clone(),
        diagnostic,
    };
    if let Some(audit) = &fixture.audit {
        *audit.lock().unwrap_or_else(|e| e.into_inner()) = report.events.clone();
    }
    fixture.in_teardown = false;
    if report.diagnostic.is_none() && remove {
        fixtures.remove(root);
    }
    report
}

fn remove_root(root: &Path, fixture: &mut GuardFixture) -> Result<(), String> {
    fixture.events.push(GuardEvent::PreDelete(
        root.to_path_buf(),
        fixture.completed.clone(),
    ));
    // Publish observed facts before attempting removal, not merely a claim after removing the root.
    if let Some(audit) = &fixture.audit {
        *audit.lock().unwrap_or_else(|e| e.into_inner()) = fixture.events.clone();
    }
    match std::fs::remove_dir_all(root) {
        Ok(()) => fixture.events.push(GuardEvent::Deleted(root.to_path_buf())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("cannot remove fixture: {e}")),
    }
    Ok(())
}
