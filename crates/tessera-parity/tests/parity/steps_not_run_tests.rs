use crate::steps_not_run::steps_not_run;

fn steps_not_run_rows() {
    crate::cases::check(1, [
        ("u3_steps_collect_bare_skips_with_nearest_headers_in_order",
            ("== index Z\nnot run: not served: index\nnot run: another reason\n== fresh status\nanswer\nnot run: not served: fresh\n", vec![
            (String::from("index Z"), String::from("not served: index")),
            (String::from("index Z"), String::from("another reason")),
            (String::from("fresh status"), String::from("not served: fresh")),
        ])),
        ("u3_steps_skip_without_prior_header_has_empty_step",
            ("not run: no header\n== later\nnot run: later reason\n", vec![(String::from(""), String::from("no header")), (String::from("later"), String::from("later reason"))])),
        ("u3_steps_ignore_labelled_and_scenario_skips",
            ("== step\nlabel: not run: unavailable\nscenario not run: unavailable\n not run: indented\nnot run: actual\n", vec![(String::from("step"), String::from("actual"))])),
        ("u3_steps_stop_at_stderr_or_exit at stderr",
            ("== first\nnot run: visible\n--- stderr ---\n== hidden\nnot run: hidden\n", vec![(String::from("first"), String::from("visible"))])),
        ("u3_steps_stop_at_stderr_or_exit at exit",
            ("== first\nnot run: visible\n--- exit 1 ---\nnot run: hidden\n", vec![(String::from("first"), String::from("visible"))])),
        ("u3_steps_without_bare_skips_are_empty",
            ("== step\nanswer\nlabel: yes\n--- exit 0 ---\n", vec![])),
    ], |(text, expected)| {
        assert_eq!(steps_not_run(text), expected);
    });
}

case_table! { steps_not_run_rows, }
