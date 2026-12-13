use super::*;

#[test]
fn rit_everyday_portuguese_spanish_and_german_without_indexed_evidence_is_silent() {
    let tmp = indexed("hook-ambiguous-silent", ORDERS_AMBIGUOUS);
    let loud: Vec<&str> = [
        "eu como pizza toda sexta",
        "faz como a gente combinou ontem",
        "roda os testes como esta e me diz o resultado",
        "commita isso como fix, nao como feat",
        "hazlo como ayer",
        "mach es wie gestern",
        "COMO combinado ontem",
        "Wie gestern bitte",
        "como JavaScript?",
        "wie MissingService?",
        "run the tests and report back",
    ]
    .into_iter()
    .filter(|prompt| !hook(&tmp.path, prompt).is_empty())
    .collect();
    assert!(loud.is_empty(), "the hook injected for {loud:?}");
}

#[test]
fn rit_verified_identifiers_or_another_structural_keyword_keep_high() {
    let tmp = indexed("hook-ambiguous-high", ORDERS_AMBIGUOUS);
    let missed: Vec<&str> = [
        "como OrderStateMachine?",
        "como submitOrder()?",
        "wie OrderStateMachine?",
        "como funciona a máquina de estados?",
        "wie funktioniert die Zustandsmaschine?",
        "onde fica a lógica dos pedidos?",
        "¿cómo se procesan los pedidos?",
        "how does OrderStateMachine work?",
    ]
    .into_iter()
    .filter(|prompt| !hook(&tmp.path, prompt).contains(HIGH))
    .collect();
    assert!(missed.is_empty(), "no structural context for {missed:?}");
}

#[test]
fn rit_subagent_hand_back_envelope_naming_indexed_symbols_is_silent() {
    let tmp = indexed("hook-ambiguous-envelope", ORDERS_AMBIGUOUS);
    let report = "how does OrderStateMachine work? submitOrder() calls into the state machine.";
    assert!(hook(&tmp.path, report).contains(HIGH));
    let envelope = format!("<agent-message from=\"agent-7f3e\">\n[Subagent hand-back] {report}\n</agent-message>");
    assert_eq!(hook(&tmp.path, &envelope), "");
}

#[test]
fn rit_indexed_prose_segments_without_keyword_or_token_get_medium() {
    let tmp = indexed("hook-ambiguous-medium", ORDERS_AMBIGUOUS);
    for prompt in ["como state machine?", "wie state machine?"] {
        let output = hook(&tmp.path, prompt);
        assert!(output.contains(MEDIUM), "{prompt}: {output}");
        assert!(output.contains("OrderStateMachine"), "{prompt}: {output}");
        assert!(!output.contains(HIGH), "{prompt}: {output}");
    }
}

#[test]
fn rit_hook_leaves_an_empty_vocab_index_unchanged() {
    let tmp = indexed("hook-empty-vocab", ORDERS_AMBIGUOUS);
    let writer = store::Store::open_writer(&database_path(&tmp.path)).unwrap();
    writer.clear_name_segment_vocab().unwrap();
    let revision = writer.revision().unwrap();
    writer.close().unwrap();

    // The noop-vocab-empty reason is not emitted, so silence is its observable outcome.
    assert_eq!(hook(&tmp.path, "como state machine?"), "", "must not emit {MEDIUM}");

    let reader = store::Store::open_reader(&database_path(&tmp.path)).unwrap();
    assert!(reader.is_name_segment_vocab_empty().unwrap());
    assert_eq!(reader.revision().unwrap(), revision);
}
