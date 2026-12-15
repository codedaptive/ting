use cli_index_progress::verbose_progress;
use ::cli_support_terminal::ASCII_GLYPHS;
use index_data::IndexPhase;
use index_data::IndexProgress;
use std::io::{self, Write};

fn feed(state: &mut (Option<IndexPhase>, i64), elapsed: f64, p: IndexProgress, out: &mut Vec<u8>) {
    verbose_progress(state, elapsed, &p, &ASCII_GLYPHS, out).unwrap();
}

/// A writer that refuses every byte, as a closed pipe does.
struct Broken;
impl Write for Broken {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> { Err(io::ErrorKind::BrokenPipe.into()) }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

#[test]
fn phases_five_percent_steps_and_scanning_counts_match_the_fork() {
    let mut state = (None, -1);
    let mut out = Vec::new();
    for (phase, current, total) in [(IndexPhase::Scanning, 1, 0), (IndexPhase::Scanning, 2, 0),
        (IndexPhase::Scanning, 1000, 0), (IndexPhase::Parsing, 1, 100),
        (IndexPhase::Parsing, 5, 100), (IndexPhase::Parsing, 6, 100), (IndexPhase::Parsing, 100, 100)] {
        verbose_progress(&mut state, 1.24, &IndexProgress { phase, current, total,
            current_file: (phase == IndexPhase::Parsing).then(|| "a.py".into()) }, &ASCII_GLYPHS, &mut out).unwrap();
    }
    assert_eq!(String::from_utf8(out).unwrap(), "[1.2s] Phase: scanning\n[1.2s]   1 files found\n[1.2s]   1,000 files found\n[1.2s] Phase: parsing\n[1.2s]   5/100 (5%) - a.py\n[1.2s]   100/100 (100%) - a.py\n");
}

#[test]
fn each_phase_is_named_and_a_new_phase_restarts_the_percentage_steps() {
    let mut state = (None, -1);
    let mut out = Vec::new();
    feed(&mut state, 2.0, IndexProgress { phase: IndexPhase::Storing, current: 9, total: 10, current_file: None }, &mut out);
    feed(&mut state, 2.0, IndexProgress { phase: IndexPhase::Resolving, current: 5, total: 100, current_file: None }, &mut out);
    // 5% is printed only because the new phase restarts the steps; the 90% earlier would have suppressed it.
    assert_eq!(String::from_utf8(out).unwrap(),
        "[2.0s] Phase: storing\n[2.0s]   9/10 (90%)\n[2.0s] Phase: resolving\n[2.0s]   5/100 (5%)\n");
}

#[test]
fn the_last_item_is_printed_even_inside_a_percentage_step() {
    let mut state = (None, -1);
    let mut out = Vec::new();
    for current in [990, 995, 1000] {
        feed(&mut state, 1.0, IndexProgress { phase: IndexPhase::Parsing, current, total: 1000, current_file: Some("a.py".into()) }, &mut out);
    }
    assert_eq!(String::from_utf8(out).unwrap(),
        "[1.0s] Phase: parsing\n[1.0s]   990/1000 (99%) - a.py\n[1.0s]   1000/1000 (100%) - a.py\n");
}

#[test]
fn the_file_suffix_is_left_out_when_absent_or_empty_and_scanning_counts_only_round_numbers() {
    let mut state = (None, -1);
    let mut out = Vec::new();
    feed(&mut state, 0.5, IndexProgress { phase: IndexPhase::Parsing, current: 1, total: 4, current_file: None }, &mut out);
    feed(&mut state, 0.5, IndexProgress { phase: IndexPhase::Parsing, current: 2, total: 4, current_file: Some(String::new()) }, &mut out);
    feed(&mut state, 0.5, IndexProgress { phase: IndexPhase::Scanning, current: 0, total: 0, current_file: None }, &mut out);
    feed(&mut state, 0.5, IndexProgress { phase: IndexPhase::Scanning, current: 999, total: 0, current_file: None }, &mut out);
    feed(&mut state, 0.5, IndexProgress { phase: IndexPhase::Scanning, current: 1000, total: 0, current_file: None }, &mut out);
    assert_eq!(String::from_utf8(out).unwrap(),
        "[0.5s] Phase: parsing\n[0.5s]   1/4 (25%)\n[0.5s]   2/4 (50%)\n[0.5s] Phase: scanning\n[0.5s]   1,000 files found\n");
}

#[test]
fn a_failed_write_is_returned_to_the_caller() {
    let mut state = (None, -1);
    let p = IndexProgress { phase: IndexPhase::Scanning, current: 1, total: 0, current_file: None };
    let error = verbose_progress(&mut state, 0.0, &p, &ASCII_GLYPHS, &mut Broken).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
}
