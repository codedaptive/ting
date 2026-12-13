//! Await in-flight inspectors off-lock and collect returned children into teardown's exclusive command owner.
use std::path::Path;
use std::time::{Duration, Instant};

use super::{guard_registry, GuardFixture};

pub fn guard_reap_inspections(
    root: &Path,
    local: &mut GuardFixture,
    deadline: Instant,
) -> Result<(), String> {
    loop {
        {
            let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
            let fixture = fixtures.get_mut(root).ok_or("metadata inspection lost its fixture")?;
            // Allocate before taking any Child: an unwind must leave every handle with a known owner.
            local.commands.reserve(fixture.inspections.len());
            fixture.inspections.retain(|_, child| match child.take() {
                Some(child) => {
                    local.commands.push(child);
                    false
                }
                None => true,
            });
            if fixture.inspections.is_empty() {
                return Ok(());
            }
        }
        if Instant::now() >= deadline {
            return Err("in-flight metadata inspection exit is unproved".to_string());
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}
