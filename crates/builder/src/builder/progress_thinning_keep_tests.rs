// codechi:test rit
use std::time::{Duration, Instant};

use super::progress_thinning::ProgressThinning;
use ::index::{IndexPhase, IndexProgress};

use IndexPhase::{Parsing, Scanning, Storing};

#[test]
fn a_build_keeps_each_rendered_line_the_first_pulse_and_one_report_a_second() {
    // (what the row shows, ms since the build started, phase, current, total, kept), in the order one build reports.
    let rows = [
        ("the scanning phase starting, no count yet", 0, Scanning, 0, 0, true),
        ("the first scanning count", 0, Scanning, 1, 0, true),
        ("a scanning count of 2", 1, Scanning, 2, 0, false),
        ("a scanning count of 999", 2, Scanning, 999, 0, false),
        ("a scanning count of 1000", 3, Scanning, 1000, 0, true),
        ("a new phase", 4, Parsing, 0, 40, true),
        ("a new percent", 5, Parsing, 1, 40, true),
        ("a repeat at the same percent", 6, Parsing, 1, 40, false),
        ("the first pulse", 7, Parsing, 0, 0, true),
        ("a pulse 10 ms later", 17, Parsing, 0, 0, false),
        ("a pulse 1 s after the last push", 1007, Parsing, 0, 0, true),
        ("a new percent after the pulse", 1010, Parsing, 2, 40, true),
        ("the same percent 490 ms later", 1500, Parsing, 2, 40, false),
        ("the same percent 1 s after the last push", 2010, Parsing, 2, 40, true),
        ("the last item", 2011, Parsing, 40, 40, true),
        ("the last item again", 2012, Parsing, 40, 40, true),
        ("storing", 2013, Storing, 1, 40, true),
        ("back to parsing", 2014, Parsing, 3, 40, true),
        ("back to storing", 2015, Storing, 1, 40, true),
        ("storing at the same percent", 2016, Storing, 1, 40, false),
    ];
    let start = Instant::now();
    let mut thinning = ProgressThinning::default();
    for (row, ms, phase, current, total, kept) in rows {
        let report = IndexProgress { phase, current, total, current_file: None };
        assert_eq!(thinning.keep(&report, start + Duration::from_millis(ms)), kept, "{row}");
    }
}
