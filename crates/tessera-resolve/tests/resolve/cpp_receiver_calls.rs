//! C++ receiver and constructor calls, using the shapes stored for argparse and doctest; an overloaded method by the
//! call's arguments.

use ::resolve_driver::ReferenceResolver;
use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, Language, NodeKind};

const HEADER: &str = "include/argparse/argparse.hpp";
const TEST: &str = "test/test_help.cpp";
const DOCTEST: &str = "test/doctest.hpp";
const SAMPLE: &str = "samples/positional_argument.cpp";

const HEADER_TEXT: &str = r#"namespace argparse {
class Argument {
public:
  Argument &help(std::string help_text) { return *this; }
  Argument &flag() { return *this; }
  Argument &action(auto callable) { return *this; }
  Argument &add_argument(auto name) { return *this; }
  void consume() {
    m_num_args_range.flag();
    const auto max = m_num_args_range.get_max();
  }
  friend std::ostream &operator<<(std::ostream &stream, const Argument &argument) {
    if (argument.is_positional(argument.m_names.front(), argument.m_prefix_chars)) {}
    return stream;
  }
  static bool is_positional(std::string_view name, std::string_view prefix_chars) { return false; }
  class NArgsRange {
  public:
    std::size_t get_max() const { return m_max; }
  };
  NArgsRange m_num_args_range{1, 1};
};
class ArgumentParser {
public:
  explicit ArgumentParser(std::string program_name = {}) {
    help();
    add_argument("-h", "--help").action([](const auto &value) {});
  }
  Argument &add_argument(auto... names) { return argument; }
  class MutuallyExclusiveGroup {
  public:
    Argument &add_argument(auto... names) { return argument; }
  };
  MutuallyExclusiveGroup &add_mutually_exclusive_group(bool required = false) { return group; }
  void parse_args(const std::vector<std::string> &arguments) {}
  void parse_args(int argc, const char *const argv[]) {}
  std::stringstream help() const { return {}; }
};
}
"#;
const TEST_TEXT: &str = r#"#include <argparse/argparse.hpp>
TEST_CASE("help") {
  argparse::ArgumentParser program("test");
  program.parse_args({"test"});
  program.add_argument("--foo").flag();
  auto &group = program.add_mutually_exclusive_group();
  group.add_argument("--first");
}
"#;
const DOCTEST_TEXT: &str = r#"namespace doctest {
class String {
public:
  String();
  String(const char* in);
};
String::String() {}
String::String(const char* in) {}
bool parseIntOption(int argc, const char* const* argv, const char* pattern, optionType type, int& res) {
  String parsedValue;
  return false;
}
}
"#;

const SAMPLE_TEXT: &str = r#"#include <argparse/argparse.hpp>
int main(int argc, char *argv[]) {
  argparse::ArgumentParser program("main");
  program.parse_args(argc, argv);
}
"#;

fn line(text: &str, fragment: &str) -> u32 {
    u32::try_from(text.lines().position(|line| line.contains(fragment)).unwrap() + 1).unwrap()
}

fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (path, text) in [(HEADER, HEADER_TEXT), (TEST, TEST_TEXT), (DOCTEST, DOCTEST_TEXT), (SAMPLE, SAMPLE_TEXT)] {
        ctx.add_file(path, text);
        let basename = path.rsplit('/').next().unwrap();
        let mut file = node(path, NodeKind::File, basename, basename, path, Language::Cpp, 1);
        file.end_line = u32::try_from(text.lines().count()).unwrap();
        ctx.add_node(file);
    }
    let mut import = node("include", NodeKind::Import, "argparse/argparse.hpp", "argparse/argparse.hpp", TEST, Language::Cpp, 1);
    import.signature = Some("#include <argparse/argparse.hpp>".into());
    ctx.add_node(import);
    let mut sample_import = node("sample_include", NodeKind::Import, "argparse/argparse.hpp", "argparse/argparse.hpp", SAMPLE, Language::Cpp, 1);
    sample_import.signature = Some("#include <argparse/argparse.hpp>".into());
    ctx.add_node(sample_import);

    for (id, kind, qualified, file, text, start, end, return_type, signature) in [
        ("argument", NodeKind::Class, "argparse::Argument", HEADER, HEADER_TEXT, "class Argument {", "NArgsRange m_num_args_range", None, None),
        ("arg_help", NodeKind::Method, "argparse::Argument::help", HEADER, HEADER_TEXT, "Argument &help(", "Argument &help(", Some("Argument"), None),
        ("flag", NodeKind::Method, "argparse::Argument::flag", HEADER, HEADER_TEXT, "Argument &flag(", "Argument &flag(", Some("Argument"), None),
        ("action", NodeKind::Method, "argparse::Argument::action", HEADER, HEADER_TEXT, "Argument &action(", "Argument &action(", Some("Argument"), None),
        ("arg_add", NodeKind::Method, "argparse::Argument::add_argument", HEADER, HEADER_TEXT, "Argument &add_argument(auto name)", "Argument &add_argument(auto name)", Some("Argument"), None),
        ("consume", NodeKind::Method, "argparse::Argument::consume", HEADER, HEADER_TEXT, "void consume()", "const auto max =", None, None),
        ("operator", NodeKind::Method, "argparse::Argument::operator<<", HEADER, HEADER_TEXT, "friend std::ostream &operator<<", "return stream;", None, None),
        ("positional", NodeKind::Method, "argparse::Argument::is_positional", HEADER, HEADER_TEXT, "static bool is_positional", "static bool is_positional", None, None),
        ("range", NodeKind::Class, "argparse::Argument::NArgsRange", HEADER, HEADER_TEXT, "class NArgsRange", "std::size_t get_max", None, None),
        ("get_max", NodeKind::Method, "argparse::Argument::NArgsRange::get_max", HEADER, HEADER_TEXT, "std::size_t get_max", "std::size_t get_max", None, None),
        ("parser", NodeKind::Class, "argparse::ArgumentParser", HEADER, HEADER_TEXT, "class ArgumentParser {", "std::stringstream help()", None, None),
        ("parser_ctor", NodeKind::Method, "argparse::ArgumentParser::ArgumentParser", HEADER, HEADER_TEXT, "explicit ArgumentParser(", "add_argument(\"-h\"", None, None),
        ("parser_add", NodeKind::Method, "argparse::ArgumentParser::add_argument", HEADER, HEADER_TEXT, "Argument &add_argument(auto... names)", "Argument &add_argument(auto... names)", Some("Argument"), None),
        ("group", NodeKind::Class, "argparse::ArgumentParser::MutuallyExclusiveGroup", HEADER, HEADER_TEXT, "class MutuallyExclusiveGroup", "    Argument &add_argument", None, None),
        ("group_add", NodeKind::Method, "argparse::ArgumentParser::MutuallyExclusiveGroup::add_argument", HEADER, HEADER_TEXT, "    Argument &add_argument", "    Argument &add_argument", Some("Argument"), None),
        ("make_group", NodeKind::Method, "argparse::ArgumentParser::add_mutually_exclusive_group", HEADER, HEADER_TEXT, "MutuallyExclusiveGroup &add_mutually_exclusive_group", "MutuallyExclusiveGroup &add_mutually_exclusive_group", Some("MutuallyExclusiveGroup"), None),
        ("parse_args_vector", NodeKind::Method, "argparse::ArgumentParser::parse_args", HEADER, HEADER_TEXT, "void parse_args(const std::vector", "void parse_args(const std::vector", None, None),
        ("parse_args_argv", NodeKind::Method, "argparse::ArgumentParser::parse_args", HEADER, HEADER_TEXT, "void parse_args(int argc", "void parse_args(int argc", None, None),
        ("parser_help", NodeKind::Method, "argparse::ArgumentParser::help", HEADER, HEADER_TEXT, "std::stringstream help()", "std::stringstream help()", None, None),
        ("string", NodeKind::Class, "doctest::String", DOCTEST, DOCTEST_TEXT, "class String", "String(const char* in);", None, None),
        ("string_decl", NodeKind::Method, "doctest::String::String", DOCTEST, DOCTEST_TEXT, "  String();", "  String();", None, Some("();")),
        ("string_decl_char", NodeKind::Method, "doctest::String::String", DOCTEST, DOCTEST_TEXT, "  String(const char* in);", "  String(const char* in);", None, Some("(const char* in);")),
        ("string_def", NodeKind::Method, "doctest::String::String", DOCTEST, DOCTEST_TEXT, "String::String()", "String::String()", None, Some("()")),
        ("string_def_char", NodeKind::Method, "doctest::String::String", DOCTEST, DOCTEST_TEXT, "String::String(const char* in)", "String::String(const char* in)", None, Some("(const char* in)")),
        ("parse_int", NodeKind::Function, "doctest::parseIntOption", DOCTEST, DOCTEST_TEXT, "bool parseIntOption", "return false;", None, None),
        ("main", NodeKind::Function, "main", SAMPLE, SAMPLE_TEXT, "int main(", "program.parse_args(argc", None, None),
    ] {
        let mut n = node(id, kind, qualified.rsplit("::").next().unwrap(), qualified, file, Language::Cpp, line(text, start));
        n.end_line = line(text, end) + u32::from(matches!(id, "argument" | "range" | "parser" | "group" | "string" | "consume" | "operator" | "parser_ctor" | "parse_int" | "main"));
        n.return_type = return_type.map(str::to_owned);
        n.signature = signature.map(str::to_owned);
        ctx.add_node(n);
    }
    ctx
}

/// The edge the resolver gives the call `name` from `from`, written as `call` in `text`.
fn resolve(from: &str, name: &str, file: &str, text: &str, call: &str) -> Option<(String, f64, ResolvedBy)> {
    let ctx = project();
    let call_line = text.lines().find(|line| line.contains(call)).unwrap();
    let mut reference = uref(from, name, EdgeKind::Calls.into(), file, Language::Cpp, line(text, call));
    reference.column = u32::try_from(call_line.find(call).unwrap()).unwrap();
    ReferenceResolver::new(&ctx).resolve_one(&reference)
        .map(|edge| (edge.target_node_id, edge.confidence, edge.resolved_by))
}

fn zit_cpp_receiver_calls(from: &str, name: &str, file: &str, text: &str, call: &str, target: &str, confidence: f64, by: ResolvedBy) {
    assert_eq!(resolve(from, name, file, text, call), Some((target.to_string(), confidence, by)), "{name}");
}

macro_rules! cases {
    ($( $case:ident: ($from:expr, $name:expr, $file:expr, $text:expr, $call:expr, $target:expr, $confidence:expr, $by:expr) ),+ $(,)?) => {
        pub(crate) const ROWS: &[crate::Case] = &[
            $((stringify!($case), || { zit_cpp_receiver_calls($from, $name, $file, $text, $call, $target, $confidence, $by); }),)+
        ];
    };
}

cases! {
    zit_cpp_receiver_calls_local: (TEST, "program.parse_args", TEST, TEST_TEXT, "program.parse_args", "parse_args_vector", 0.9, ResolvedBy::InstanceMethod),
    zit_cpp_receiver_calls_overload_by_arguments: ("main", "program.parse_args", SAMPLE, SAMPLE_TEXT, "program.parse_args", "parse_args_argv", 0.9, ResolvedBy::InstanceMethod),
    zit_cpp_receiver_calls_chain: (TEST, "program.add_argument().flag", TEST, TEST_TEXT, "program.add_argument", "flag", 0.85, ResolvedBy::InstanceMethod),
    zit_cpp_receiver_calls_field: ("consume", "m_num_args_range.get_max", HEADER, HEADER_TEXT, "m_num_args_range.get_max", "get_max", 0.9, ResolvedBy::InstanceMethod),
    zit_cpp_receiver_calls_parameter: ("operator", "argument.is_positional", HEADER, HEADER_TEXT, "argument.is_positional", "positional", 0.9, ResolvedBy::InstanceMethod),
    zit_cpp_receiver_calls_inferred_group: (TEST, "group.add_argument", TEST, TEST_TEXT, "group.add_argument", "group_add", 0.9, ResolvedBy::InstanceMethod),
    zit_cpp_receiver_calls_implicit_this: ("parser_ctor", "help", HEADER, HEADER_TEXT, "help();", "parser_help", 0.9, ResolvedBy::InstanceMethod),
    zit_cpp_receiver_calls_implicit_chain: ("parser_ctor", "add_argument().action", HEADER, HEADER_TEXT, "add_argument(\"-h\"", "action", 0.85, ResolvedBy::InstanceMethod),
    zit_cpp_receiver_calls_constructor: ("parse_int", "String::String/0", DOCTEST, DOCTEST_TEXT, "String parsedValue", "string_def", 0.9, ResolvedBy::QualifiedName),
}

pub(crate) const CASES: &[crate::Case] = &[
    // `NArgsRange` has no `flag` and no base, so the call links nothing, not `Argument::flag` by its name.
    ("zit_cpp_receiver_calls_lacking_method", || {
        assert_eq!(resolve("consume", "m_num_args_range.flag", HEADER, HEADER_TEXT, "m_num_args_range.flag"), None);
    }),
];
