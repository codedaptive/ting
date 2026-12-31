use super::harness::Harness;
use std::io::{BufRead, Write};

pub fn pick_harnesses(detected: &[Harness], input: &mut dyn BufRead, out: &mut dyn Write) -> Vec<Harness> {
    let mut selected = Vec::new();
    for harness in detected {
        let _ = write!(out, "wire {}? [y/N] ", harness.id());
        let _ = out.flush();
        let mut line = String::new();
        if input.read_line(&mut line).is_ok() && matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes") {
            selected.push(*harness);
        }
    }
    selected
}
