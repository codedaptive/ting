// codechi:test rit
//! `cpp_data_member`: a class's own member, not a method's local or a nested class's member, a base's member to four
//! bases deep, comments ignored.

use super::super::cpp_base_memo::CppBaseMemo;
use super::cpp_data_member::cpp_data_member;
use super::cpp_receiver_decl::CppReceiverDecl;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

const FILE: &str = "model.h";
const TEXT: &str = "class Base {
  Table* table_;
};
class Derived : public Base {
  void fill() {
    int local = 0;
  }
  // Wrong shown_;
  Right shown_;
  struct Inner {
    Leaf leaf_;
  };
};
struct L0 : L1 {
};
struct L1 : L2 {
};
struct L2 : L3 {
};
struct L3 : L4 {
};
struct L4 : L5 {
  Deep deep4_;
};
struct L5 {
  Deep deep5_;
};
";

fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(FILE, TEXT);
    for (id, kind, qualified, start, end) in [
        ("base", NodeKind::Class, "Base", 1, 3),
        ("derived", NodeKind::Class, "Derived", 4, 13),
        ("fill", NodeKind::Method, "Derived::fill", 5, 7),
        ("inner", NodeKind::Struct, "Derived::Inner", 10, 12),
        ("l0", NodeKind::Struct, "L0", 14, 15),
        ("l1", NodeKind::Struct, "L1", 16, 17),
        ("l2", NodeKind::Struct, "L2", 18, 19),
        ("l3", NodeKind::Struct, "L3", 20, 21),
        ("l4", NodeKind::Struct, "L4", 22, 24),
        ("l5", NodeKind::Struct, "L5", 25, 27),
    ] {
        let mut n = node(id, kind, qualified.rsplit("::").next().unwrap_or(qualified), qualified, FILE, Language::Cpp, start);
        n.end_line = end;
        ctx.add_node(n);
    }
    ctx
}

fn member(written: &str, pointer: bool, scope: &str, holder: &str) -> Option<CppReceiverDecl> {
    Some(CppReceiverDecl {
        written: written.into(),
        pointer,
        scope: scope.into(),
        holder_id: holder.into(),
        initializer: None,
        callers: true,
    })
}

#[test]
fn zut_cpp_data_member_of_each_class() {
    let ctx = project();
    let mut failures = Vec::new();
    for (row, owner, name, want) in [
        ("the class's own member, past a commented one", "Derived", "shown_", member("Right", false, "Derived", "derived")),
        ("a base's pointer member", "Derived", "table_", member("Table", true, "Base", "base")),
        ("a method's local is not a member", "Derived", "local", None),
        ("a nested class's member is not the outer class's", "Derived", "leaf_", None),
        ("the nested class's own member", "Derived::Inner", "leaf_", member("Leaf", false, "Derived::Inner", "inner")),
        ("a base four deep", "L0", "deep4_", member("Deep", false, "L4", "l4")),
        ("a base five deep is not looked at", "L0", "deep5_", None),
        ("a name no class declares", "Derived", "missing_", None),
    ] {
        let got = cpp_data_member(owner, name, &ctx, &CppBaseMemo::default());
        if got != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
