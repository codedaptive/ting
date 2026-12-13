//! Ports fork 4fdda779 __tests__/cobol-sequence-area-period.test.ts:86-117: a short final fixed-format line must
//! be indexed with its symbols, not stored as a parse error. Joins source-files, extract, index and store.
//! This checks the outcome only; there is no machine-speed or elapsed-time assertion.

use super::fixture::Indexed;
use ::shared_model::{Language, NodeKind};

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_cobol_sequence_area_period_indexes_the_program_and_paragraph", || {
        let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HANGY.\n       PROCEDURE DIVISION.\n       MAIN-PARA.\n           DISPLAY \"X\"\n    .\n";
        let index = Indexed::new("rit-cobol-sequence-area", &[("hangy.cob", source)]);
        assert_eq!(index.result.files_indexed, 1);
        assert_eq!(index.result.files_errored, 0);
        let file = index.store.file_by_path("hangy.cob").unwrap().unwrap();
        assert_eq!(file.language, Language::Cobol);
        assert!(
            file.errors.as_ref().is_none_or(|errors| errors.is_empty()),
            "{file:?}"
        );
        assert_eq!(index.named("hangy.cob", "HANGY").kind, NodeKind::Module);
        assert_eq!(
            index.named("hangy.cob", "MAIN-PARA").kind,
            NodeKind::Function
        );
    }),
];
