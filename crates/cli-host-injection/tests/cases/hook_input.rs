use super::*;

#[test]
fn zut_invalid_null_nonobject_empty_and_envelopes_are_silent() {
    let (p, e) = setup();
    for raw in ["not json", "null", "5", r#"{"prompt":""}"#, r#"{"prompt":"yes"}"#, r#"{"prompt":"<system-reminder>trace</system-reminder><agent-message from=\"x\">how does login work?</agent-message>"}"#, r#"{"prompt":"<system-reminder>trace</system-reminder><task-notification>how does login work?</task-notification>"}"#, r#"{"prompt":"<system-reminder>trace</system-reminder><cross-session-message from=\"x\">how does login work?</cross-session-message>"}"#] {
        assert_eq!(run(raw, &p, &e), (0, String::new(), String::new()), "{raw}");
    }
    assert_eq!(e.state.opens.get(), 0);
}

#[test]
fn zut_no_reachable_index_is_silent() {
    let (mut p, e) = setup(); p.initialized.clear();
    assert_eq!(run(r#"{"prompt":"how does login work?"}"#, &p, &e), (0, String::new(), String::new()));
    assert_eq!(e.state.opens.get(), 0);
}

#[test]
fn zut_input_read_error_keeps_the_bytes_already_read() {
    // Serves the payload in buffer-sized pieces, then fails instead of reporting the end.
    struct Partial { sent: usize }
    impl Read for Partial {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let bytes = br#"{"prompt":"how does login work?"}"#;
            if self.sent == bytes.len() { return Err(io::Error::other("read failed")); }
            let n = buf.len().min(bytes.len() - self.sent);
            buf[..n].copy_from_slice(&bytes[self.sent..self.sent + n]);
            self.sent += n;
            Ok(n)
        }
    }
    let (p, e) = setup(); let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(run_prompt_hook(Path::new("/work"), &mut Partial { sent: 0 }, None, &p, &e, &ASCII_GLYPHS, &mut out, &mut err), 0);
    assert_eq!(String::from_utf8(out).unwrap(), high("result", "call explore for more", ""));
    assert!(err.is_empty()); assert_eq!(e.state.closes.get(), 1);
}

#[test]
fn zut_large_explore_text_is_capped_before_wrapping() {
    let (p, mut e) = setup(); e.text = "x".repeat(9001);
    assert_eq!(run(r#"{"prompt":"how does login work?"}"#, &p, &e), (0, high(&format!("{}\n…(truncated; call explore for the rest)", "x".repeat(9000)), "call explore for more", ""), String::new()));
    assert_eq!(e.state.closes.get(), 1);
}

#[test]
fn zut_panic_in_engine_is_swallowed() {
    struct PanicEngine;
    impl HookEngine for PanicEngine {
        fn rebuild_in_progress(&self, _: &Path) -> bool { panic!("engine failure") }
        fn open(&self, _: &Path) -> Option<Box<dyn HookIndex>> { panic!("engine failure") }
    }
    let (p, _) = setup(); let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(run_prompt_hook(Path::new("/work"), &mut Cursor::new(r#"{"prompt":"how does login work?"}"#), None, &p, &PanicEngine, &ASCII_GLYPHS, &mut out, &mut err), 0);
    assert!(out.is_empty() && err.is_empty());
}

#[test]
fn zut_prompt_without_keyword_token_or_prose_word_never_consults_probes() {
    // Empty of prose candidates in search's own `extract_prose_candidates` tests.
    let (p, e) = setup();
    assert_eq!(run(r#"{"prompt":"fix the bug in v2 at 1234"}"#, &p, &e), (0, String::new(), String::new()));
    assert!(p.asked.borrow().is_empty());
    assert_eq!(e.state.opens.get(), 0);
}

#[test]
fn zut_payload_cwd_absent_relative_and_absolute_set_where_the_plan_starts() {
    for (raw, start) in [
        (r#"{"prompt":"how does login work?"}"#, "/work"),
        (r#"{"prompt":"how does login work?","cwd":"pkg/api"}"#, "/work/pkg/api"),
        (r#"{"prompt":"how does login work?","cwd":"/elsewhere/app"}"#, "/elsewhere/app"),
    ] {
        let (mut p, e) = setup(); p.initialized.clear();
        run(raw, &p, &e);
        assert_eq!(p.asked.borrow().first(), Some(&PathBuf::from(start)), "{raw}");
    }
}

#[test]
fn zut_segment_medium_empty_matches_use_stripped_prose_words_and_close() {
    let (p, e) = setup();
    e.state.vocab_usable.set(true);
    assert_eq!(run(r#"{"prompt":"<system-reminder>secret inventory</system-reminder>state machine"}"#, &p, &e), (0, String::new(), String::new()));
    assert_eq!(*e.state.segment_words.borrow(), vec![vec!["state".to_string(), "machine".to_string()]]);
    assert!(e.state.queries.borrow().is_empty());
    assert_eq!(*e.state.events.borrow(), ["vocab_usable", "close"]);
    assert_eq!(e.state.closes.get(), 1);
}
