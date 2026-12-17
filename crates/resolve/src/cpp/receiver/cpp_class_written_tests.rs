// codechi:test rit
//! `cpp_class_written`: argparse's classes by C++ name lookup from a member's scope and from a file including the
//! header; an enum and an unknown name name no class.

use super::super::c_macro_rename_memo::CMacroRenameMemo;
use super::super::cpp_base_memo::CppBaseMemo;
use super::super::cpp_declared_memos::CppDeclaredMemos;
use super::super::cpp_includer_memo::CppIncluderMemo;
use super::super::cpp_macro_memo::CppMacroMemo;
use super::super::cpp_template_memo::CppTemplateMemo;
use super::super::cpp_using_memo::CppUsingMemo;
use super::cpp_class_written::cpp_class_written;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

const HEADER: &str = "include/argparse/argparse.hpp";
const TEST: &str = "test/test_help.cpp";

const HEADER_TEXT: &str = r#"namespace argparse {
enum class default_arguments { none, help };
class Argument {
public:
  Argument &help(std::string help_text) { return *this; }
  class NArgsRange {
  public:
    std::size_t get_max() const { return m_max; }
  };
  NArgsRange m_num_args_range{1, 1};
};
class ArgumentParser {
public:
  Argument &add_argument(auto... names) { return argument; }
};
}
"#;
const TEST_TEXT: &str = "#include <argparse/argparse.hpp>\nTEST_CASE(\"help\") {\n  argparse::ArgumentParser program(\"test\");\n}\n";

/// The argparse header's enum, classes and members at their lines in `HEADER_TEXT`, and the test file including it.
fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(HEADER, HEADER_TEXT);
    ctx.add_file(TEST, TEST_TEXT);
    let mut file = node(TEST, NodeKind::File, "test_help.cpp", "test_help.cpp", TEST, Language::Cpp, 1);
    file.end_line = 4;
    ctx.add_node(file);
    let mut import = node("include", NodeKind::Import, "argparse/argparse.hpp", "argparse/argparse.hpp", TEST, Language::Cpp, 1);
    import.signature = Some("#include <argparse/argparse.hpp>".into());
    ctx.add_node(import);
    for (id, kind, qualified, start, end) in [
        ("modes", NodeKind::Enum, "argparse::default_arguments", 2, 2),
        ("argument", NodeKind::Class, "argparse::Argument", 3, 11),
        ("arg_help", NodeKind::Method, "argparse::Argument::help", 5, 5),
        ("range", NodeKind::Class, "argparse::Argument::NArgsRange", 6, 9),
        ("parser", NodeKind::Class, "argparse::ArgumentParser", 12, 15),
        ("parser_add", NodeKind::Method, "argparse::ArgumentParser::add_argument", 14, 14),
    ] {
        let mut n = node(id, kind, qualified.rsplit("::").next().unwrap_or(qualified), qualified, HEADER, Language::Cpp, start);
        n.end_line = end;
        ctx.add_node(n);
    }
    ctx
}

#[test]
fn zut_cpp_class_written_by_lookup() {
    let ctx = project();
    let (templates, usings, bases) = (CppTemplateMemo::default(), CppUsingMemo::default(), CppBaseMemo::default());
    let (renames, includers, macros) = (CMacroRenameMemo::default(), CppIncluderMemo::default(), CppMacroMemo::default());
    let imports = JsImportResolver::new();
    let memos = CppDeclaredMemos {
        templates: &templates,
        usings: &usings,
        bases: &bases,
        renames: &renames,
        includers: &includers,
        macros: &macros,
        imports: &imports,
    };
    let mut failures = Vec::new();
    for (row, written, holder, scope, file, line, want) in [
        ("nested class from its enclosing class", "NArgsRange", "arg_help", "argparse::Argument", HEADER, 10, Some("range")),
        ("qualified class from the including file", "argparse::ArgumentParser", TEST, "", TEST, 3, Some("parser")),
        ("sibling class from a member function", "Argument", "parser_add", "argparse::ArgumentParser::add_argument", HEADER, 14, Some("argument")),
        ("an enum is no class", "default_arguments", "arg_help", "argparse::Argument", HEADER, 10, None),
        ("an unknown name", "Missing", "arg_help", "argparse::Argument", HEADER, 10, None),
    ] {
        let Some(holder) = ctx.get_node_by_id(holder) else {
            failures.push(format!("{row}: no holder"));
            continue;
        };
        let r = uref(&holder.id, written, EdgeKind::References.into(), file, Language::Cpp, line);
        let got = cpp_class_written(written, &holder, scope, &r, &ctx, &memos).map(|n| n.id);
        if got.as_deref() != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
