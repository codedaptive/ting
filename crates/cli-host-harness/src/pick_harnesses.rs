//! `pick_harnesses`: the interactive picker over the detected harnesses.

use super::harness::Harness;
use std::io::{BufRead, Write};

/// Shows the detected harnesses numbered from 1, all selected. Each line of numbers (separated by spaces or commas)
/// toggles those entries, `a` selects all, and an empty line or the end of input confirms the selection shown.
pub fn pick_harnesses(detected: &[Harness], input: &mut dyn BufRead, out: &mut dyn Write) -> Vec<Harness> {
    let mut selected = vec![true; detected.len()];
    loop {
        let _ = writeln!(out, "Harnesses to wire (numbers toggle, a selects all, Enter confirms):");
        for (index, harness) in detected.iter().enumerate() {
            let mark = if selected[index] { "x" } else { " " };
            let _ = writeln!(out, "  [{mark}] {}. {}", index + 1, harness.id());
        }
        let mut line = String::new();
        if input.read_line(&mut line).unwrap_or(0) == 0 || line.trim().is_empty() {
            break;
        }
        if line.trim() == "a" {
            selected.fill(true);
            continue;
        }
        let numbers = line.split([' ', ',']).filter_map(|word| word.trim().parse::<usize>().ok());
        for number in numbers.filter(|n| (1..=detected.len()).contains(n)) {
            selected[number - 1] = !selected[number - 1];
        }
    }
    detected.iter().zip(selected).filter(|(_, on)| *on).map(|(harness, _)| *harness).collect()
}
