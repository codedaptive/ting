// codechi:test rit
//! Recovery U2, C++ brace scopes: for a C++ file whose tree has errors, the pinned walker takes each declaration's
//! namespaces and enclosing classes from the source's braces (visitInCppBraceScope, tree-sitter.ts:1517-1535), ends a
//! class-like node at the `}` that closes its body (cppBodyEnd, 1542-1547) and opens that body as a class scope
//! (openCppClassScope, 1550-1556), as scanned by languages/cpp-brace-scopes.ts. The fixtures are the pinned
//! __tests__/cpp-brace-scopes.test.ts rocksdb shape: the macro call in `struct cacheline_aligned(64U) HandleImpl`
//! makes error recovery close `FixedTable` at that struct's `};`. The recovered trees were read from the pinned
//! tree-sitter-cpp wasm under web-tree-sitter 0.25.10, the runtime and grammar revision the crate binds:
//!   class-only: class_specifier FixedTable [0-171] (line 1-6); struct_specifier Opts [176-207] and class_specifier
//!     AutoTable [213-232] at the top level; braces: FixedTable `{`17 closes at 209 (line 11), Opts `{`188 at 206.
//!   namespaced: clock_cache's declaration_list closes at 389, so class_specifier AutoTable [392-455] sits in rocksdb's
//!     body; the braces put it in rocksdb and clock_cache (clock_cache `{`42 closes at 458).
//! Expected values are the pinned walk of those trees with the mapping below (no pre-parse, no hooks).

use super::native_fixture::Native;
use super::observe::{kinds_named, node_named};
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::LanguageExtractor;
use crate::tree_sitter::{parse_source, ParseEncoding};
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;

const CLASS_ONLY: &str = "class FixedTable {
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

const NAMESPACED: &str = "namespace rocksdb {
namespace clock_cache {

class FixedTable : public BaseTable {
 public:
  struct cacheline_aligned(64U) HandleImpl : public ClockHandle {
    RelaxedAtomic<uint32_t> displacements{};
    bool standalone = false;
  };

  struct Opts : public BaseOpts {
    explicit Opts(size_t size) : BaseOpts(0), size(size) {}
    size_t size;
  };

  void Insert(const Opts& opts);
};

class AutoTable : public BaseTable {
 public:
  void Erase();
};

}  // namespace clock_cache
}  // namespace rocksdb
";

/// Extracts a fixture that is meant to be a recovered parse: the parse must carry an error, so the fixture cannot
/// silently become ordinary syntax and the brace-scope path is the one under test. The guard parses in UTF-16, the
/// encoding the walker extracts from.
fn extract_recovered(source: &str) -> ExtractionResult {
    let native = cpp_aggregates();
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&LanguageExtractor::grammar(&native)).expect("language");
    let (tree, _) = parse_source(&mut parser, source, ParseEncoding::Utf16).expect("tree");
    assert!(tree.root_node().has_error(), "fixture is meant to be a recovered parse");
    extract_tree_sitter("src/clock_cache.h", source, &native)
}

fn cpp_aggregates() -> Native {
    let mut native = Native::new("cpp", Language::Cpp);
    native.classes = &["class_specifier"];
    native.structs = &["struct_specifier"];
    native
}

fn qualified<'a>(result: &'a ExtractionResult, name: &str) -> Option<&'a str> {
    node_named(result, name).map(|n| n.qualified_name.as_str())
}

// Expected (tree-sitter.ts:1542-1547, 2711-2724): a class-like node of a file walked in brace scopes ends at the `}`
// that closes its body (offset 209, line 11), not where error recovery ended the tree's node (line 6).
#[test]
fn recovery_u2_an_error_recovered_cpp_class_ends_at_the_brace_closing_its_body() {
    let result = extract_recovered(CLASS_ONLY);
    assert_eq!(node_named(&result, "FixedTable").map(|n| n.end_line), Some(11));
}

// Expected (tree-sitter.ts:1517-1535, 1550-1556): FixedTable's body is opened as a class scope, so `Opts`, which the
// tree put at the top level, is walked with FixedTable on the stack: `FixedTable::Opts`, contained by FixedTable.
#[test]
fn recovery_u2_a_struct_error_recovery_moved_out_of_its_class_keeps_the_class_scope() {
    let result = extract_recovered(CLASS_ONLY);
    assert_eq!(kinds_named(&result, "Opts"), [NodeKind::Struct]);
    assert_eq!(qualified(&result, "Opts"), Some("FixedTable::Opts"));
    let fixed = node_named(&result, "FixedTable").expect("FixedTable");
    let opts = node_named(&result, "Opts").expect("Opts");
    assert!(result
        .edges
        .iter()
        .any(|e| e.kind == EdgeKind::Contains && e.source == fixed.id && e.target == opts.id));
}

// Expected (tree-sitter.ts:1517-1535, cpp-brace-scopes.ts NestedIntervals.at): a class scope holds only the offsets
// inside its braces, so `AutoTable` after FixedTable's `}` is a top-level class again. Asserted beside `Opts`, which
// the same scope holds, so the release is not satisfied by a scope that never opened.
#[test]
fn recovery_u2_a_brace_class_scope_is_released_after_its_closing_brace() {
    let result = extract_recovered(CLASS_ONLY);
    assert_eq!(
        (qualified(&result, "Opts"), qualified(&result, "AutoTable")),
        (Some("FixedTable::Opts"), Some("AutoTable"))
    );
}

// Expected (tree-sitter.ts:1517-1535, 2205-2225): the namespaces come from the braces around each declaration, so
// `AutoTable`, which recovery left in rocksdb's body after clock_cache's tree node closed, is
// `rocksdb::clock_cache::AutoTable`, and FixedTable's struct is `rocksdb::clock_cache::FixedTable::Opts`.
#[test]
fn recovery_u2_error_recovered_cpp_declarations_take_their_namespaces_from_the_braces() {
    let result = extract_recovered(NAMESPACED);
    assert_eq!(
        (qualified(&result, "FixedTable"), qualified(&result, "Opts"), qualified(&result, "AutoTable")),
        (
            Some("rocksdb::clock_cache::FixedTable"),
            Some("rocksdb::clock_cache::FixedTable::Opts"),
            Some("rocksdb::clock_cache::AutoTable")
        )
    );
}
