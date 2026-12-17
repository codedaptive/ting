// codechi:test zit
//! Free format and short sequence-area endings.
use super::cobol_support::{extract, node};
use ::shared::NodeKind;

#[test]
fn zit_cobol_free_format_preserves_lines() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. FREEPROG.\nPROCEDURE DIVISION.\nDO-WORK.\n    DISPLAY 'HI'.\n";
    let result = extract("freeprog.cbl", source);
    node(&result, NodeKind::Module, "FREEPROG", 1, 5);
    node(&result, NodeKind::Function, "DO-WORK", 4, 5);
}

#[test]
fn zit_cobol_sequence_area_period_with_newline() {
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HANGY.\n       PROCEDURE DIVISION.\n       MAIN-PARA.\n           DISPLAY \"X\"\n    .\n";
    let result = extract("hangy.cob", source);
    node(&result, NodeKind::Module, "HANGY", 1, 5);
    node(&result, NodeKind::Function, "MAIN-PARA", 4, 5);
}

#[test]
fn zit_cobol_sequence_area_period_without_newline() {
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HANGY.\n       PROCEDURE DIVISION.\n       MAIN-PARA.\n           DISPLAY \"X\"\n    .";
    let result = extract("hangy-no-newline.cob", source);
    node(&result, NodeKind::Module, "HANGY", 1, 5);
    node(&result, NodeKind::Function, "MAIN-PARA", 4, 5);
}
