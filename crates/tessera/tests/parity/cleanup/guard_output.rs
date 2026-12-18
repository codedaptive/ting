// codechi:test rit
//! Observe a lookup's own exit off the registry lock under a fixture-only 60 s hang guard, failing closed past it.
//! The lookup is never signalled; its group goes through the shared observation round. Only collected output moves
//! its exit proof to completed; the root stays for its owner and remains marked busy during collection.
use std::io::Read;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::process::Output;
use std::time::{Duration, Instant};

use super::{guard_observation_round, guard_registry, GuardObservationController};

pub fn guard_output(root: &Path, pid: u32) -> Result<Output, String> {
    guard_output_with(root, pid, None)
}

/// `script` selects logical deadline points and probe steps for one collection; the physical deadline still applies.
/// None uses the real kernel and clock.
fn guard_output_with(
    root: &Path,
    pid: u32,
    mut script: Option<&mut GuardObservationController>,
) -> Result<Output, String> {
    let mut process = {
        let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
        let fixture = fixtures
            .get_mut(root)
            .ok_or("fixture has no creation record")?;
        // Teardown or collection owns this root off-lock; refuse without inspecting its reserved handles.
        if fixture.in_teardown {
            return Err(
                "lookup collection refused: fixture busy off the lock (teardown or collection)".to_string(),
            );
        }
        let index = fixture
            .processes
            .iter()
            .position(|p| p.child.id() == pid)
            .ok_or("lookup has no creation-owned Child")?;
        let process = fixture.processes.remove(index);
        fixture.in_teardown = true;
        process
    };
    let mut events = Vec::new();
    let result = catch_unwind(AssertUnwindSafe(|| {
        let deadline = Instant::now() + natural_collection_allowance();
        let mut seen = Vec::new();
        let proof = loop {
            process.status = process.child.try_wait().map_err(|e| e.to_string())?;
            // Without a script this probes the real kernel: a fixture's injected errno applies to its teardown only.
            if let Some(proof) = guard_observation_round(
                &process,
                None,
                &mut events,
                deadline,
                script.as_deref_mut(),
                &mut seen,
            )? {
                break proof;
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        if let Some(mut pipe) = process.child.stdout.take() {
            pipe.read_to_end(&mut stdout).map_err(|e| e.to_string())?;
        }
        if let Some(mut pipe) = process.child.stderr.take() {
            pipe.read_to_end(&mut stderr).map_err(|e| e.to_string())?;
        }
        Ok((
            Output {
                status: proof.status,
                stdout,
                stderr,
            },
            proof,
        ))
    }))
    .unwrap_or_else(|_| Err("observation panicked; ownership retained".to_string()));
    let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
    let fixture = fixtures.entry(root.to_path_buf()).or_default();
    fixture.events.append(&mut events);
    let output = match result {
        Ok((output, proof)) => {
            fixture.completed.push(proof);
            Ok(output)
        }
        Err(why) => {
            // Error or panic leaves the lookup pending for its owner; its pipes may already have been consumed.
            fixture.processes.push(process);
            Err(why)
        }
    };
    fixture.in_teardown = false;
    output
}

/// Fixture-only 60 s hang guard for natural exit and non-signalling group observation, before output reads.
/// It starts off the registry lock and fails closed past its deadline; it is not the stop code's 20 s budget.
fn natural_collection_allowance() -> Duration {
    Duration::from_secs(60)
}

#[cfg(test)]
#[path = "guard_output_tests.rs"]
mod guard_output_tests;
