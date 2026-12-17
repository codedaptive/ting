// codechi:test zit
// Fork 4fdda779 languages/python.ts:4-18: grammar, declaration mappings and field names.
use super::PythonExtractor;
use crate::tree_sitter::LanguageExtractor;
use ::shared::Language;

#[test]
fn zut_python_grammar_and_language() {
    assert_eq!(PythonExtractor.grammar(), ::kernel::langs::grammar_for("python").unwrap());
    assert_eq!(PythonExtractor.language(), Language::Python);
}

#[test]
fn zut_python_type_lists_and_fields_match_the_fork() {
    let python = PythonExtractor;
    assert_eq!(python.function_types(), ["function_definition"]);
    assert_eq!(python.class_types(), ["class_definition"]);
    assert_eq!(python.method_types(), ["function_definition"]);
    assert_eq!(python.import_types(), ["import_statement", "import_from_statement"]);
    assert_eq!(python.call_types(), ["call"]);
    assert_eq!(python.variable_types(), ["assignment"]);
    assert!(python.interface_types().is_empty());
    assert!(python.struct_types().is_empty());
    assert!(python.enum_types().is_empty());
    assert!(python.type_alias_types().is_empty());
    assert_eq!(
        (python.name_field(), python.body_field(), python.params_field(), python.return_field()),
        ("name", "body", "parameters", "return_type")
    );
}
