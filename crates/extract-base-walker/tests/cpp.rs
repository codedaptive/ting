//! The macro in HandleImpl makes tree-sitter close FixedTable too early.
use extract_base_context::LanguageExtractor;
use extract_base_positions::{parse_source, ParseEncoding};
use extract_base_walker::extract_tree_sitter;
use shared::{EdgeKind, ExtractionResult, Language, NodeKind};

struct Cpp;
impl LanguageExtractor for Cpp {
    fn language(&self) -> Language {
        Language::Cpp
    }
    fn grammar(&self) -> tree_sitter::Language {
        kernel::langs::grammar_for("cpp").unwrap()
    }
    fn class_types(&self) -> &'static [&'static str] {
        &["class_specifier"]
    }
    fn struct_types(&self) -> &'static [&'static str] {
        &["struct_specifier"]
    }
}
fn node_named<'a>(result: &'a ExtractionResult, name: &str) -> Option<&'a shared::Node> {
    result.nodes.iter().find(|n| n.name == name)
}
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
    let native = Cpp;
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&LanguageExtractor::grammar(&native)).expect("language");
    let (tree, _) = parse_source(&mut parser, source, ParseEncoding::Utf16).expect("tree");
    assert!(tree.root_node().has_error(), "fixture is meant to be a recovered parse");
    extract_tree_sitter("src/clock_cache.h", source, &native)
}

fn qualified<'a>(result: &'a ExtractionResult, name: &str) -> Option<&'a str> {
    node_named(result, name).map(|n| n.qualified_name.as_str())
}

#[test]
fn recovered_declarations_follow_class_and_namespace_braces() {
    let result = extract_recovered(CLASS_ONLY);
    let fixed = node_named(&result, "FixedTable").unwrap();
    let opts = node_named(&result, "Opts").unwrap();
    assert_eq!(fixed.end_line, 11);
    assert_eq!(opts.kind, NodeKind::Struct);
    assert_eq!(opts.qualified_name, "FixedTable::Opts");
    assert_eq!(qualified(&result, "AutoTable"), Some("AutoTable"));
    assert!(result
        .edges
        .iter()
        .any(|e| e.kind == EdgeKind::Contains && e.source == fixed.id && e.target == opts.id));

    let result = extract_recovered(NAMESPACED);
    assert_eq!(
        (
            qualified(&result, "FixedTable"),
            qualified(&result, "Opts"),
            qualified(&result, "AutoTable")
        ),
        (
            Some("rocksdb::clock_cache::FixedTable"),
            Some("rocksdb::clock_cache::FixedTable::Opts"),
            Some("rocksdb::clock_cache::AutoTable")
        )
    );
}
