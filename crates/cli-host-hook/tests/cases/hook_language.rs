use super::*;

#[test]
fn rit_everyday_portuguese_spanish_and_german_without_indexed_evidence_is_silent() {
    let root = Path::new("/work");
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
    .filter(|prompt| !hook(root, prompt).is_empty())
    .collect();
    assert!(loud.is_empty(), "the hook injected for {loud:?}");
}

#[test]
fn rit_verified_identifiers_or_another_structural_keyword_keep_high() {
    let root = Path::new("/work");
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
    .filter(|prompt| !hook(root, prompt).contains(HIGH))
    .collect();
    assert!(missed.is_empty(), "no structural context for {missed:?}");
}

#[test]
fn rit_subagent_hand_back_envelope_naming_indexed_symbols_is_silent() {
    let root = Path::new("/work");
    let report = "how does OrderStateMachine work? submitOrder() calls into the state machine.";
    assert!(hook(root, report).contains(HIGH));
    let envelope = format!("<agent-message from=\"agent-7f3e\">\n[Subagent hand-back] {report}\n</agent-message>");
    assert_eq!(hook(root, &envelope), "");
}

#[test]
fn rit_indexed_prose_segments_without_keyword_or_token_get_medium() {
    let root = Path::new("/work");
    for prompt in ["como state machine?", "wie state machine?"] {
        let output = hook(root, prompt);
        assert!(output.contains(MEDIUM), "{prompt}: {output}");
        assert!(output.contains("OrderStateMachine"), "{prompt}: {output}");
        assert!(!output.contains(HIGH), "{prompt}: {output}");
    }
}

#[test]
fn empty_vocabulary_gives_no_context() {
    let root = Path::new("/work");
    let hook = PromptHookCliCommand::new(
        |_, _| Box::new(Probes { initialized: [PathBuf::from("/work")].into(), ..Default::default() }),
        |_, _| Box::new(Engine { open: true, ..Default::default() }),
    );
    let request = request(root, payload(root, "como state machine?"), json!(GlyphChoice::of(&ASCII_GLYPHS)));
    assert_eq!(hook.answer(&call(&request)), CliCommandAnswer::default());
}
