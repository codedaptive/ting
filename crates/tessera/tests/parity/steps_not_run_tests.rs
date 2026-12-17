// codechi:test zut
use crate::steps_not_run::steps_not_run;

#[test]
fn u3_steps_collect_bare_skips_with_nearest_headers_in_order() {
    assert_eq!(
        steps_not_run("== index Z\nnot run: not served: index\nnot run: another reason\n== fresh status\nanswer\nnot run: not served: fresh\n"),
        vec![
            ("index Z".into(), "not served: index".into()),
            ("index Z".into(), "another reason".into()),
            ("fresh status".into(), "not served: fresh".into()),
        ]
    );
}

#[test]
fn u3_steps_skip_without_prior_header_has_empty_step() {
    assert_eq!(
        steps_not_run("not run: no header\n== later\nnot run: later reason\n"),
        vec![("".into(), "no header".into()), ("later".into(), "later reason".into())]
    );
}

#[test]
fn u3_steps_ignore_labelled_and_scenario_skips() {
    assert_eq!(
        steps_not_run("== step\nlabel: not run: unavailable\nscenario not run: unavailable\n not run: indented\nnot run: actual\n"),
        vec![("step".into(), "actual".into())]
    );
}

#[test]
fn u3_steps_stop_at_stderr_or_exit() {
    assert_eq!(
        steps_not_run("== first\nnot run: visible\n--- stderr ---\n== hidden\nnot run: hidden\n"),
        vec![("first".into(), "visible".into())]
    );
    assert_eq!(
        steps_not_run("== first\nnot run: visible\n--- exit 1 ---\nnot run: hidden\n"),
        vec![("first".into(), "visible".into())]
    );
}

#[test]
fn u3_steps_without_bare_skips_are_empty() {
    assert_eq!(steps_not_run("== step\nanswer\nlabel: yes\n--- exit 0 ---\n"), vec![]);
}
