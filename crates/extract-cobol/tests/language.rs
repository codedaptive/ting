use extract_base_context::contracts::language;
use extract_probes::memory_walk;
use extract_cobol::CobolExtractor;
use shared_model::Language;

#[test]
fn cobol_grammar() {
    let text = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       PROCEDURE DIVISION.\n           STOP RUN.\n";
    language(&CobolExtractor, Language::Cobol, "a.cbl", text, memory_walk);
}
