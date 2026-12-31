// codechi:test zit
//! `open_cpp_body_scope`: a class-like node of a file walked in brace scopes ends at the `}` closing its body
//! (f2b04c92 tree-sitter.ts:1537-1556).

use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::members_types::native_fixture::Native;
use ::shared::ExtractionResult;
use ::shared::Language;

/// The pinned cpp-brace-scopes rocksdb shape: error recovery ends `FixedTable` at the inner struct's `};` (line 6);
/// its own `}` is on line 11.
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

fn end_line(source: &str, name: &str) -> Option<u32> {
    let mut native = Native::new("cpp", Language::Cpp);
    native.classes = &["class_specifier"];
    native.structs = &["struct_specifier"];
    let result: ExtractionResult = extract_tree_sitter("src/table.h", source, &native);
    result.nodes.iter().find(|n| n.name == name).map(|n| n.end_line)
}

// 1542-1547: the end is the closing brace's position, not the recovered tree node's.
#[test]
fn a_recovered_class_ends_at_its_closing_brace() {
    assert_eq!(end_line(RECOVERED, "FixedTable"), Some(11));
}

// 1543: outside brace scopes the tree's end stands.
#[test]
fn a_clean_class_keeps_the_tree_end() {
    assert_eq!(end_line("class A {\n};\n", "A"), Some(2));
}
