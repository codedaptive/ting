// codechi:test rit
//! `cpp_overload_for`: deleted overloads dropped, then the best fit, the first on a tie.

use super::cpp_overload_for::cpp_overload_for;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

const HEADER: &str = "struct P {
  void parse_args(const std::vector<std::string> &arguments) {}
  void parse_args(int argc, const char *const argv[]) {}
  void reset(T* p) = delete;
  void reset(int p);
  void reset(long p) = delete;
  void put(int a);
  void put(long a);
};";
const CALLS: &str = "int main(int argc, char *argv[]) {
  program.parse_args(argc, argv);
  program.parse_args({\"test\"});
  program.reset(p);
  program.put(1);
  program.parse_args;
}";

fn method(id: &str, name: &str, line: u32) -> Node {
    let mut n = node(id, NodeKind::Method, name, &format!("P::{name}"), "p.hpp", Language::Cpp, line);
    n.end_line = line;
    n
}

#[test]
fn zut_cpp_overload_for() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("p.hpp", HEADER);
    ctx.add_file("main.cpp", CALLS);
    let (vector, argv) = (method("vector", "parse_args", 2), method("argv", "parse_args", 3));
    let (deleted, int, deleted_long) = (method("deleted", "reset", 4), method("int", "reset", 5), method("long", "reset", 6));
    let (put_int, put_long) = (method("put_int", "put", 7), method("put_long", "put", 8));
    let mut failures = Vec::new();
    for (row, candidates, name, line, want) in [
        ("two arguments: the two-parameter overload", vec![vector.clone(), argv.clone()], "parse_args", 2, Some("argv")),
        ("one argument: the one-parameter overload", vec![argv.clone(), vector.clone()], "parse_args", 3, Some("vector")),
        ("a deleted overload is dropped", vec![deleted.clone(), int.clone()], "reset", 4, Some("int")),
        ("all deleted: the first", vec![deleted, deleted_long], "reset", 4, Some("deleted")),
        ("a tie: the first", vec![put_long, put_int], "put", 5, Some("put_long")),
        ("no arguments read: the first", vec![vector.clone(), argv], "parse_args", 6, Some("vector")),
        ("one candidate", vec![int], "reset", 2, Some("int")),
        ("none", vec![], "reset", 2, None),
    ] {
        let mut r = uref("main", &format!("program.{name}"), EdgeKind::Calls.into(), "main.cpp", Language::Cpp, line);
        r.column = 2;
        let got = cpp_overload_for(candidates, name, &r, &ctx).map(|n| n.id);
        if got.as_deref() != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
