# Conditions

- `CobolExtractor` — SQL INCLUDE without a period preserves the next variable and paragraph: tests/contracts/cobol_copybooks.rs::zit_cobol_sql_include_without_period
- `CobolExtractor` — SQL INCLUDE with a period creates an import and a reference at the directive: tests/contracts/cobol_copybooks.rs::zit_cobol_explore_sql_include_precondition
- `CobolExtractor` — a data copybook owns the fields under its top-level record: tests/contracts/cobol_copybooks.rs::zit_cobol_data_copybook
- `CobolExtractor` — a procedure copybook keeps paragraph ranges and PERFORM calls: tests/contracts/cobol_copybooks.rs::zit_cobol_procedure_copybook
- `CobolExtractor` — FILLER is skipped and the next field survives: tests/contracts/cobol_copybooks.rs::zit_cobol_filler_skipped
- `CobolExtractor` — free format preserves module and paragraph lines: tests/contracts/cobol_format.rs::zit_cobol_free_format_preserves_lines
- `CobolExtractor` — a sequence-area period before a final newline preserves the last paragraph: tests/contracts/cobol_format.rs::zit_cobol_sequence_area_period_with_newline
- `CobolExtractor` — a sequence-area period at EOF preserves the last paragraph: tests/contracts/cobol_format.rs::zit_cobol_sequence_area_period_without_newline
- `CobolExtractor` — PROGRAM-ID names a module spanning the program: tests/contracts/cobol_program.rs::zit_cobol_program_module
- `CobolExtractor` — sections own their paragraphs and carry a SECTION signature: tests/contracts/cobol_program.rs::zit_cobol_section_paragraph_extents
- `CobolExtractor` — PERFORM, GO TO and literal targets yield calls while variable targets do not: tests/contracts/cobol_program.rs::zit_cobol_perform_go_to_and_literal_calls
- `CobolExtractor` — COPY preserves its statement and links its copybook: tests/contracts/cobol_program.rs::zit_cobol_copy_import
- `CobolExtractor` — groups own qualified fields and condition names become constants: tests/contracts/cobol_program.rs::zit_cobol_data_items_nested_and_condition
- `CobolExtractor` — write sites reference variables and skip RETURN-CODE: tests/contracts/cobol_refs.rs::zit_cobol_write_sites_and_special_registers
- `CobolExtractor` — CICS TRANSID resolves literals and known values and skips unknown variables: tests/contracts/cobol_refs.rs::zit_cobol_cics_transid_literal_and_value
- `CobolExtractor` — CICS XCTL links a literal program as a call: tests/contracts/cobol_refs.rs::zit_cobol_cics_xctl_literal_program
- Language configurations parse their own sample and agree on hook answers across encodings: tests/language.rs::cobol_grammar
