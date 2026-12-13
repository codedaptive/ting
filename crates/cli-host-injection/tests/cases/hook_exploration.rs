use super::*;

#[test]
fn zut_unverified_token_reads_the_vocab_once_and_closes_silently_for_either_result() {
    for usable in [true, false] {
        let (p, e) = setup(); e.state.vocab_usable.set(usable);
        assert_eq!(run(r#"{"prompt":"como OrderStateMachine?"}"#, &p, &e), (0, String::new(), String::new()));
        assert!(!e.state.names.borrow().is_empty());
        assert!(e.state.queries.borrow().is_empty());
        assert_eq!(*e.state.events.borrow(), ["vocab_usable", "close"]);
        assert_eq!(e.state.closes.get(), 1);
    }
}

#[test]
fn zut_prose_only_reads_the_vocab_once_and_closes_silently_for_either_result() {
    for usable in [true, false] {
        let (p, e) = setup(); e.state.vocab_usable.set(usable);
        assert_eq!(run(r#"{"prompt":"refresh the inventory totals nightly"}"#, &p, &e), (0, String::new(), String::new()));
        assert!(e.state.names.borrow().is_empty());
        assert!(e.state.queries.borrow().is_empty());
        assert_eq!(*e.state.events.borrow(), ["vocab_usable", "close"]);
        assert_eq!(e.state.closes.get(), 1);
    }
}

#[test]
fn zut_keyword_high_never_reads_the_vocab() {
    let (p, e) = setup();
    assert_eq!(run(r#"{"prompt":"how does login work?"}"#, &p, &e), (0, high("result", "call explore for more", ""), String::new()));
    assert_eq!(*e.state.events.borrow(), ["close"]);
    assert_eq!(e.state.closes.get(), 1);
}

#[test]
fn zut_verified_token_high_never_reads_the_vocab() {
    let (p, mut e) = setup(); e.verified = true;
    assert_eq!(run(r#"{"prompt":"como OrderStateMachine?"}"#, &p, &e), (0, high("result", "call explore for more", ""), String::new()));
    assert!(!e.state.names.borrow().is_empty());
    assert_eq!(*e.state.events.borrow(), ["close"]);
    assert_eq!(e.state.closes.get(), 1);
}

#[test]
fn zut_explore_error_and_blank_output_are_silent_and_close() {
    for (error, text) in [(true, "error"), (false, " \n ")] {
        let (p, mut e) = setup(); e.error = error; e.text = text.into();
        assert_eq!(run(r#"{"prompt":"how does login work?"}"#, &p, &e), (0, String::new(), String::new()));
        assert_eq!(e.state.closes.get(), 1);
    }
}

#[test]
fn zut_rebuild_before_open_is_silent() {
    let (p, e) = setup(); *e.state.rebuild.borrow_mut() = vec![true];
    assert_eq!(run(r#"{"prompt":"how does login work?"}"#, &p, &e), (0, String::new(), String::new()));
    assert_eq!(e.state.opens.get(), 0);
}

#[test]
fn zut_open_failure_is_silent() {
    let (p, mut e) = setup(); e.open = false;
    assert_eq!(run(r#"{"prompt":"how does login work?"}"#, &p, &e), (0, String::new(), String::new()));
    assert_eq!(e.state.closes.get(), 0);
}

#[test]
fn zut_rebuild_after_open_warns_and_continues() {
    let (p, e) = setup(); *e.state.rebuild.borrow_mut() = vec![false, true];
    assert_eq!(run(r#"{"prompt":"how does login work?"}"#, &p, &e), (0, high("result", "call explore for more", ""), format!("[!] An index rebuild (\"{PROGRAM_NAME} index\") is running in another process — this answer comes from the part of the index it has rebuilt so far.\n")));
    assert_eq!(e.state.closes.get(), 1);
}
