// codechi:test rit
//! `visit_in_cpp_brace_scope`: an error-recovered C++ file takes its enclosing classes from its braces
//! (f2b04c92 tree-sitter.ts:1517-1535).

use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::members_types::native_fixture::Native;
use ::shared::ExtractionResult;
use ::shared::Language;

/// The pinned cpp-brace-scopes rocksdb shape: the macro call in `struct cacheline_aligned(64U) HandleImpl` makes
/// error recovery close `FixedTable` at that struct's `};`, leaving `Opts` and `AutoTable` at the top level.
const RECOVERED: &str = "class FixedTable {
 public:
  struct cacheline_aligned(64U) HandleImpl : public ClockHandle {
    RelaxedAtomic<uint32_t> displacements{};
    bool standalone = false;
  };

  struct Opts {
    int size;
  };
};

class AutoTable {
};
";

fn extract(source: &str) -> ExtractionResult {
    let mut native = Native::new("cpp", Language::Cpp);
    native.classes = &["class_specifier"];
    native.structs = &["struct_specifier"];
    extract_tree_sitter("src/table.h", source, &native)
}

fn qualified<'a>(result: &'a ExtractionResult, name: &str) -> Option<&'a str> {
    result.nodes.iter().find(|n| n.name == name).map(|n| n.qualified_name.as_str())
}

// 1524-1530: at declaration level the braces' class scope replaces the stack the tree left.
#[test]
fn a_declaration_moved_out_of_its_class_is_walked_in_the_class() {
    assert_eq!(qualified(&extract(RECOVERED), "Opts"), Some("FixedTable::Opts"));
}

// 1534: a class scope ends at its closing brace, so the class after it is top-level again.
#[test]
fn a_class_scope_is_released_after_its_brace() {
    assert_eq!(qualified(&extract(RECOVERED), "AutoTable"), Some("AutoTable"));
}

// 1015-1017: a clean tree is not walked in brace scopes, so the tree's own scopes stand.
#[test]
fn a_clean_tree_keeps_its_own_scopes() {
    let result = extract("class A { struct B {}; };\nclass C {};\n");
    assert_eq!((qualified(&result, "B"), qualified(&result, "C")), (Some("A::B"), Some("C")));
}
