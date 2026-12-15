#[path = "cases/parse_index_args_tests.rs"]
mod parse_index_args_tests;
#[path = "cases/phase_line_tests.rs"]
mod phase_line_tests;
#[path = "cases/print_index_result_tests.rs"]
mod print_index_result_tests;
#[path = "cases/verbose_progress_tests.rs"]
mod verbose_progress_tests;

use cli_index_progress::{format_number, log_line, phase_line, LogStyle};
use cli_support_terminal::{ClackLevel, ASCII_GLYPHS};
use index_data::{IndexPhase, IndexProgress};

#[test]
fn decimal_groups() {
    for (n, expected) in [(0, "0"), (999, "999"), (1000, "1,000"), (1000000, "1,000,000")] {
        assert_eq!(format_number(n), expected);
    }
}

#[test]
fn line_styles() {
    for (level, plain, symbol) in [
        (ClackLevel::Message, "", "|"),
        (ClackLevel::Success, "[OK] ", "*"),
        (ClackLevel::Info, "[i] ", "•"),
        (ClackLevel::Warn, "[!] ", "!"),
        (ClackLevel::Error, "[ERR] ", "x"),
    ] {
        let mut out = Vec::new();
        log_line(LogStyle::Plain, level, "first\nnext", &ASCII_GLYPHS, &mut out).unwrap();
        assert_eq!(out, format!("{plain}first\nnext\n").as_bytes());
        out.clear();
        log_line(LogStyle::Clack, level, "first\nnext", &ASCII_GLYPHS, &mut out).unwrap();
        assert_eq!(out, format!("|\n{symbol}  first\n|  next\n").as_bytes());
    }
}

#[test]
fn full_sink() {
    let mut out = &mut [][..];
    for style in [LogStyle::Plain, LogStyle::Clack] {
        assert!(log_line(style, ClackLevel::Message, "", &ASCII_GLYPHS, &mut out).is_err());
    }
    let p = IndexProgress { phase: IndexPhase::Parsing, current: 1, total: 1, current_file: None };
    let mut last = None;
    assert!(phase_line(&mut last, &p, &mut out).is_err());
    assert_eq!(last, Some(p.phase));
}
