//! Kill and boundedly reap owned inspection children; unreaped handles stay with the retained fixture.
use std::process::Child;
use std::time::{Duration, Instant};

pub fn guard_reap_commands(commands: &mut Vec<Child>, deadline: Instant) -> Result<(), String> {
    for child in commands.iter_mut() {
        let _ = child.kill();
        loop {
            match child.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(2));
                }
                _ => return Err("signal/probe child exit is unproved".to_string()),
            }
        }
    }
    commands.clear();
    Ok(())
}
