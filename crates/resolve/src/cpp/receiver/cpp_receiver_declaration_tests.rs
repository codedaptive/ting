// codechi:test rit
//! `cpp_receiver_declaration`: a file caller's local, a parameter, an `auto` local's initializer, the caller class's
//! data member, a file-level variable, a range-for `auto` and a commented-out declaration.

use super::super::cpp_base_memo::CppBaseMemo;
use super::cpp_receiver_decl::CppReceiverDecl;
use super::cpp_receiver_declaration::cpp_receiver_declaration;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

const HEADER: &str = "include/argparse/argparse.hpp";
const HEADER_TEXT: &str = "namespace argparse {
class Argument {
public:
  void consume() {
    const auto max = m_num_args_range.get_max();
  }
  friend std::ostream &operator<<(std::ostream &stream, const Argument &argument) {
    if (argument.is_positional(argument.m_names.front(), argument.m_prefix_chars)) {}
    return stream;
  }
  class NArgsRange {
  public:
    std::size_t get_max() const { return m_max; }
  };
  NArgsRange m_num_args_range{1, 1};
};
}
";
const TEST: &str = "test/test_help.cpp";
const TEST_TEXT: &str = r#"#include <argparse/argparse.hpp>
TEST_CASE("help") {
  argparse::ArgumentParser program("test");
  program.parse_args({"test"});
  auto &group = program.add_mutually_exclusive_group();
  group.add_argument("--first");
}
"#;
const LOOP: &str = "src/loop.cpp";
const LOOP_TEXT: &str = "Gadget gadget;
void run(Items xs) {
  for (auto &x : xs) {
    x.go();
  }
  Bar item;
  // Foo item;
  /* Baz item; */
  item.go();
  gadget.go();
  nothing.go();
}
";

fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (path, text) in [(HEADER, HEADER_TEXT), (TEST, TEST_TEXT), (LOOP, LOOP_TEXT)] {
        ctx.add_file(path, text);
    }
    for (id, kind, qualified, file, start, end) in [
        ("test", NodeKind::File, "test_help.cpp", TEST, 1, 7),
        ("argument", NodeKind::Class, "argparse::Argument", HEADER, 2, 16),
        ("consume", NodeKind::Method, "argparse::Argument::consume", HEADER, 4, 6),
        ("operator", NodeKind::Method, "argparse::Argument::operator<<", HEADER, 7, 10),
        ("range", NodeKind::Class, "argparse::Argument::NArgsRange", HEADER, 11, 14),
        ("get_max", NodeKind::Method, "argparse::Argument::NArgsRange::get_max", HEADER, 13, 13),
        ("run", NodeKind::Function, "run", LOOP, 2, 12),
    ] {
        let mut n = node(id, kind, qualified.rsplit("::").next().unwrap_or(qualified), qualified, file, Language::Cpp, start);
        n.end_line = end;
        ctx.add_node(n);
    }
    ctx
}

fn decl(written: &str, scope: &str, holder: &str, initializer: Option<&str>, callers: bool) -> Option<CppReceiverDecl> {
    Some(CppReceiverDecl {
        written: written.into(),
        pointer: false,
        scope: scope.into(),
        holder_id: holder.into(),
        initializer: initializer.map(str::to_owned),
        callers,
    })
}

#[test]
fn zut_cpp_receiver_declaration_of_each_receiver() {
    let ctx = project();
    let mut failures = Vec::new();
    for (row, from, file, line, receiver, want) in [
        ("a file caller's local", "test", TEST, 4, "program", decl("argparse::ArgumentParser", "", "test", None, false)),
        ("an auto local's initializer", "test", TEST, 6, "group", decl("auto", "", "test", Some("program.add_mutually_exclusive_group()"), false)),
        ("a parameter", "operator", HEADER, 8, "argument", decl("Argument", "argparse::Argument::operator<<", "operator", None, true)),
        ("the caller class's data member", "consume", HEADER, 5, "m_num_args_range", decl("NArgsRange", "argparse::Argument", "argument", None, true)),
        ("a local past commented-out ones", "run", LOOP, 9, "item", decl("Bar", "run", "run", None, true)),
        ("a file-level variable above a free function", "run", LOOP, 10, "gadget", decl("Gadget", "run", "run", None, false)),
        ("a range-for auto has no initializer", "run", LOOP, 4, "x", None),
        ("a name nothing declares", "run", LOOP, 11, "nothing", None),
    ] {
        let r = uref(from, receiver, EdgeKind::Calls.into(), file, Language::Cpp, line);
        let got = cpp_receiver_declaration(receiver, &r, &ctx, &CppBaseMemo::default());
        if got != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
