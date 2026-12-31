// codechi:test rit
//! Fork c-cpp.ts:260-307 at 4fdda779, recoverSingleArgMacroDefinedName.

use super::recover_single_arg_macro_defined_name::recover_single_arg_macro_defined_name;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn a_prior_declarator_macro_recovers_the_argument_in_c_and_cpp() {
    let source = "#define NATIVE_FN(name) void name()\nNATIVE_FN(real_name) {}";
    for grammar in ["c", "cpp"] {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&::kernel::langs::grammar_for(grammar).unwrap()).unwrap();
        let tree = parser.parse(source, None).unwrap();
        let function = tree.root_node().named_child(1).unwrap();
        assert_eq!(recover_single_arg_macro_defined_name(function, &WalkSource::utf8(source)).as_deref(), Some("real_name"), "{grammar}");
        assert_eq!(recover_single_arg_macro_defined_name(tree.root_node(), &WalkSource::utf8(source)), None);
    }
}

#[test]
fn absent_undefined_and_non_declarator_definitions_are_not_guessed() {
    for source in [
        "NATIVE_FN(real_name) {}",
        "#define NATIVE_FN(name) register(name)\nNATIVE_FN(real_name) {}",
        "#define NATIVE_FN(name) typedef int name()\nNATIVE_FN(real_name) {}",
        "#define NATIVE_FN(name) void other()\nNATIVE_FN(real_name) {}",
        "#define NATIVE_FN(a, b) void a()\nNATIVE_FN(real_name) {}",
        "#define NATIVE_FN(name) void name()\n#undef NATIVE_FN\nNATIVE_FN(real_name) {}",
        "#define NATIVE_FN(name) void name()\n#if FLAG\n#endif\nNATIVE_FN(real_name) {}",
    ] {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&::kernel::langs::grammar_for("cpp").unwrap()).unwrap();
        let tree = parser.parse(source, None).unwrap();
        let root = tree.root_node();
        let function = root.named_child(root.named_child_count() - 1).unwrap();
        assert_eq!(recover_single_arg_macro_defined_name(function, &WalkSource::utf8(source)), None, "{source}");
    }
}
