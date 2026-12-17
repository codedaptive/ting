// codechi:test rit
//! Fork `name-matcher.ts:7684-7699`: a chain link keeps what its receiver is named after.

use super::scala_chain_admits::scala_chain_admits;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn admits(n: &Node, receiver: &str, files: &[(&str, &str)]) -> bool {
    let mut ctx = MemoryContext::default();
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    let r = uref("caller", &n.name, EdgeKind::Calls.into(), "main.scala", Language::Scala, 2);
    scala_chain_admits(n, receiver, &r, &ctx)
}

fn of(kind: NodeKind, qualified: &str, file: &str) -> Node {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    node("n", kind, name, qualified, file, Language::Scala, 3)
}

#[test]
fn a_candidate_in_the_same_file_is_kept_whatever_the_receiver() {
    assert!(admits(&of(NodeKind::Method, "Router::action", "main.scala"), "opt", &[]));
}

#[test]
fn a_member_needs_a_receiver_word_of_its_owner() {
    assert!(admits(&of(NodeKind::Method, "Opt::action", "opt.scala"), "opt", &[]));
    assert!(!admits(&of(NodeKind::Method, "Router::action", "router.scala"), "opt", &[]));
}

#[test]
fn a_member_on_an_unread_receiver_is_dropped() {
    assert!(!admits(&of(NodeKind::Field, "Opt::action", "opt.scala"), "", &[]));
}

#[test]
fn an_object_is_kept_only_when_the_receiver_names_its_package() {
    let files = [("alley.scala", "package alleycats.std\nobject map\n")];
    assert!(!admits(&of(NodeKind::Module, "map", "alley.scala"), "arbitrary", &files));
    assert!(admits(&of(NodeKind::Module, "map", "alley.scala"), "alleycats.std", &files));
}

#[test]
fn a_package_function_is_dropped_but_an_extension_method_is_kept() {
    let files = [("ops.scala", "object Ops {\n  extension (xs: Seq[Int])\n    def map(f: Int) = xs\n}\n")];
    assert!(!admits(&of(NodeKind::Function, "map", "pkg.scala"), "xs", &[("pkg.scala", "\n\ndef map() = 1\n")]));
    assert!(admits(&of(NodeKind::Function, "map", "ops.scala"), "xs", &files));
}

#[test]
fn another_kind_is_kept() {
    assert!(admits(&of(NodeKind::EnumMember, "Color::Red", "color.scala"), "palette", &[]));
}
