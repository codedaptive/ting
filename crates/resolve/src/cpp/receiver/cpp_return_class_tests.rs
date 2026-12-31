// codechi:test rit
//! `cpp_return_class`: argparse's methods return the classes C++ lookup finds from their own scope; a return type
//! lookup misses falls to the one class of that name the project declares, and to none when two share it.

use super::super::c_macro_rename_memo::CMacroRenameMemo;
use super::super::cpp_base_memo::CppBaseMemo;
use super::super::cpp_declared_memos::CppDeclaredMemos;
use super::super::cpp_includer_memo::CppIncluderMemo;
use super::super::cpp_macro_memo::CppMacroMemo;
use super::super::cpp_template_memo::CppTemplateMemo;
use super::super::cpp_using_memo::CppUsingMemo;
use super::cpp_return_class::cpp_return_class;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

const HEADER: &str = "include/argparse/argparse.hpp";
const OTHER: &str = "include/other.hpp";
const TEST: &str = "test/test_help.cpp";

const HEADER_TEXT: &str = r#"namespace argparse {
class Argument {
public:
  Argument &help(std::string help_text) { return *this; }
};
class ArgumentParser {
public:
  Argument &add_argument(auto... names) { return argument; }
  class MutuallyExclusiveGroup {
  public:
    Argument &add_argument(auto... names) { return argument; }
  };
  MutuallyExclusiveGroup &add_mutually_exclusive_group(bool required = false) { return group; }
  void parse_args(auto args) {}
  String describe() const;
  Twin twin() const;
};
}
"#;
const OTHER_TEXT: &str = "namespace doctest {\nclass String {};\n}\nnamespace one {\nclass Twin {};\n}\nnamespace two {\nclass Twin {};\n}\n";

/// The argparse header's classes and methods at their lines in `HEADER_TEXT`; `OTHER` declares one `String` class
/// and two `Twin` classes outside `argparse`.
fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(HEADER, HEADER_TEXT);
    ctx.add_file(OTHER, OTHER_TEXT);
    for (id, kind, qualified, file, start, end, returns) in [
        ("argument", NodeKind::Class, "argparse::Argument", HEADER, 2, 5, None),
        ("parser", NodeKind::Class, "argparse::ArgumentParser", HEADER, 6, 17, None),
        ("parser_add", NodeKind::Method, "argparse::ArgumentParser::add_argument", HEADER, 8, 8, Some("Argument")),
        ("group", NodeKind::Class, "argparse::ArgumentParser::MutuallyExclusiveGroup", HEADER, 9, 12, None),
        ("make_group", NodeKind::Method, "argparse::ArgumentParser::add_mutually_exclusive_group", HEADER, 13, 13, Some("MutuallyExclusiveGroup")),
        ("parse_args", NodeKind::Method, "argparse::ArgumentParser::parse_args", HEADER, 14, 14, None),
        ("describe", NodeKind::Method, "argparse::ArgumentParser::describe", HEADER, 15, 15, Some("String")),
        ("twin", NodeKind::Method, "argparse::ArgumentParser::twin", HEADER, 16, 16, Some("Twin")),
        ("string", NodeKind::Class, "doctest::String", OTHER, 2, 2, None),
        ("twin_one", NodeKind::Class, "one::Twin", OTHER, 5, 5, None),
        ("twin_two", NodeKind::Class, "two::Twin", OTHER, 8, 8, None),
    ] {
        let mut n = node(id, kind, qualified.rsplit("::").next().unwrap_or(qualified), qualified, file, Language::Cpp, start);
        n.end_line = end;
        n.return_type = returns.map(str::to_owned);
        ctx.add_node(n);
    }
    ctx
}

#[test]
fn zut_cpp_return_class_by_scope_then_sole_name() {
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
    let r = uref(TEST, "program.add_argument().help", EdgeKind::Calls.into(), TEST, Language::Cpp, 3);
    let mut failures = Vec::new();
    for (row, method, want) in [
        ("sibling class from the method's scope", "parser_add", Some("argument")),
        ("nested class of the method's class", "make_group", Some("group")),
        ("no return type", "parse_args", None),
        ("the one class of that name, outside lookup", "describe", Some("string")),
        ("two classes of that name, outside lookup", "twin", None),
    ] {
        let Some(method) = ctx.get_node_by_id(method) else {
            failures.push(format!("{row}: no method"));
            continue;
        };
        let got = cpp_return_class(&method, &r, &ctx, &memos).map(|n| n.id);
        if got.as_deref() != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
