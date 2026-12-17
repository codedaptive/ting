// codechi:test rit
//! `cpp_implicit_this_method`: the innermost class's method, an enclosing class's or a base's; `this` stays in the
//! innermost class; a shadowing local or a free function gives none.

use super::super::cpp_base_memo::CppBaseMemo;
use super::cpp_implicit_this_method::cpp_implicit_this_method;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

const HEADER: &str = "argparse.hpp";
const TEXT: &str = r#"namespace argparse {
class Argument {
public:
  Argument &help(std::string help_text) { return *this; }
  std::size_t width() const { return 1; }
  class NArgsRange {
  public:
    std::size_t get_max() const { return width(); }
    std::size_t get_min() const { return this->width(); }
  };
};
class Printer {
public:
  void flush() {}
};
class ArgumentParser : public Printer {
public:
  explicit ArgumentParser(std::string program_name = {}) {
    help();
    flush();
  }
  void show(Callback help) {
    help();
  }
  std::stringstream help() const { return {}; }
};
void free_fn() {
  help();
}
}
"#;

/// argparse's `Argument` (with `help`, `width` and the nested `NArgsRange`), `Printer` (with `flush`) and
/// `ArgumentParser : Printer` (with its constructor, `show` and `help`), and the free function `argparse::free_fn`.
fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(HEADER, TEXT);
    for (id, kind, qualified, start, end) in [
        ("argument", NodeKind::Class, "argparse::Argument", 2, 11),
        ("arg_help", NodeKind::Method, "argparse::Argument::help", 4, 4),
        ("width", NodeKind::Method, "argparse::Argument::width", 5, 5),
        ("range", NodeKind::Class, "argparse::Argument::NArgsRange", 6, 10),
        ("get_max", NodeKind::Method, "argparse::Argument::NArgsRange::get_max", 8, 8),
        ("get_min", NodeKind::Method, "argparse::Argument::NArgsRange::get_min", 9, 9),
        ("printer", NodeKind::Class, "argparse::Printer", 12, 15),
        ("flush", NodeKind::Method, "argparse::Printer::flush", 14, 14),
        ("parser", NodeKind::Class, "argparse::ArgumentParser", 16, 26),
        ("parser_ctor", NodeKind::Method, "argparse::ArgumentParser::ArgumentParser", 18, 21),
        ("show", NodeKind::Method, "argparse::ArgumentParser::show", 22, 24),
        ("parser_help", NodeKind::Method, "argparse::ArgumentParser::help", 25, 25),
        ("free_fn", NodeKind::Function, "argparse::free_fn", 27, 29),
    ] {
        let name = qualified.rsplit("::").next().unwrap_or_default();
        let mut n = node(id, kind, name, qualified, HEADER, Language::Cpp, start);
        n.end_line = end;
        ctx.add_node(n);
    }
    ctx
}

#[test]
fn zut_cpp_implicit_this_method() {
    let ctx = project();
    let mut failures = Vec::new();
    for (row, caller, name, receiver, line, want) in [
        ("bare call: the caller's class over Argument::help", "parser_ctor", "help", "bare", 19, Some("parser_help")),
        ("this call in the caller's class", "parser_ctor", "help", "this", 19, Some("parser_help")),
        ("a nested class's member reaches the outer class", "get_max", "width", "bare", 8, Some("width")),
        ("this stays in the nested class", "get_min", "width", "this", 9, None),
        ("a method only on a base", "parser_ctor", "flush", "bare", 20, Some("flush")),
        ("a free function caller", "free_fn", "help", "bare", 28, None),
        ("a parameter named like the method", "show", "help", "bare", 23, None),
    ] {
        let Some(caller) = ctx.get_node_by_id(caller) else {
            failures.push(format!("{row}: no caller node"));
            continue;
        };
        let r = uref(&caller.id, name, EdgeKind::Calls.into(), HEADER, Language::Cpp, line);
        let got = cpp_implicit_this_method(name, receiver, &caller, &r, &ctx, &CppBaseMemo::default()).map(|n| n.id);
        if got.as_deref() != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
