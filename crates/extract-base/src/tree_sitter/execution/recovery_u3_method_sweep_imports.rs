// codechi:test rit
//! Test-only decision rows of the pinned import path (f2b04c92 src/extraction/tree-sitter.ts): extractImport's
//! successful-hook branch (4776-4835: the module reference and the per-language binding dispatch with its node-type
//! gates), emitImportBindingRefs (4977-5007), emitRustUseBindingRefs (5050-5104), emitPhpUseRefs (5114-5120),
//! pushPhpUseRef (5162-5173) and emitRubyRequireRefs (5131-5159), each on its language's native parse. The import
//! hook here only reports success, so what is linked is the walker's own work.

use super::native_fixture::Native;
use super::observe::extract_checked;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::ImportHookOutcome;
use crate::tree_sitter::ImportInfo;
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// A hook that handles every import as module `module`, leaving the module reference to the walker unless
/// `handled_refs`.
struct Hooked {
    handled_refs: bool,
}
impl LanguageHooks for Hooked {
    fn extract_import(&self, _node: Node, _statement_source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        ImportHookOutcome::Handled(ImportInfo {
            module_name: "module".into(),
            signature: "import".into(),
            handled_refs: self.handled_refs,
        })
    }
}

fn hooked(
    grammar_id: &'static str,
    language: Language,
    imports: &'static [&'static str],
    handled_refs: bool,
) -> Native {
    Native {
        imports,
        hooks: Box::new(Hooked { handled_refs }),
        ..Native::bound(grammar_id, language)
    }
}

/// Import references in emission order with line and column.
fn import_refs(result: &ExtractionResult) -> Vec<(&str, u32, u32)> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports))
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect()
}

fn import_names(result: &ExtractionResult) -> Vec<&str> {
    import_refs(result).into_iter().map(|(name, _, _)| name).collect()
}

// Pinned (extractImport 4782-4791): the module reference sits where the statement starts; a binding sits at its own
// name (emitImportBindingRefs 4980-4989).
#[test]
fn guard_recovery_u3_import_module_reference_sits_at_the_statement() {
    let result = extract_checked(
        "src/test.ts",
        "\n  import Foo from './x';\n",
        &hooked("typescript", Language::Typescript, &["import_statement"], false),
    );
    assert_eq!(import_refs(&result), [("module", 2, 2), ("Foo", 2, 9)]);
}

// Pinned (emitImportBindingRefs 4978-4979): `import x = require('./x')` has an import_require_clause, no import_clause,
// so it binds no name; only the module reference is linked.
#[test]
fn guard_recovery_u3_ts_import_require_binds_no_name() {
    let result = extract_checked(
        "src/test.ts",
        "import x = require('./x');\n",
        &hooked("typescript", Language::Typescript, &["import_statement"], false),
    );
    assert_eq!(import_names(&result), ["module"]);
}

// Pinned (extractImport 4816 gate `node.type === 'use_declaration'`): a hooked Rust `extern crate` is no use
// declaration, so its crate name is not linked as a binding.
#[test]
fn guard_recovery_u3_rust_hooked_extern_crate_links_no_binding() {
    let result = extract_checked(
        "src/test.rs",
        "extern crate serde;\n",
        &hooked("rust", Language::Rust, &["extern_crate_declaration"], true),
    );
    assert_eq!(result.nodes.len(), 2);
    assert_eq!(import_names(&result), Vec::<&str>::new());
}

// Pinned (extractImport 4808 gate `node.type === 'import_from_statement'`): a hooked Python `import os` is no from
// import, so no imported name is linked.
#[test]
fn guard_recovery_u3_python_hooked_import_statement_links_no_name() {
    let result = extract_checked(
        "src/test.py",
        "import os\n",
        &hooked("python", Language::Python, &["import_statement"], true),
    );
    assert_eq!(result.nodes.len(), 2);
    assert_eq!(import_names(&result), Vec::<&str>::new());
}

// Pinned (emitRustUseBindingRefs 5055-5072, 5097-5103): each binding sits where its own path is written: an identifier
// leaf at the leaf, a scoped leaf at the start of its path.
#[test]
fn guard_recovery_u3_rust_use_bindings_sit_at_their_written_paths() {
    let result = extract_checked("src/test.rs", "use a::{b, c::D};\n", &hooked("rust", Language::Rust, &["use_declaration"], true));
    assert_eq!(import_refs(&result), [("a::b", 1, 8), ("a::c::D", 1, 11)]);
}

// Pinned (emitRustUseBindingRefs 5064-5078): nested groups prefix each item with every enclosing group path, and the
// `pub` visibility is no binding.
#[test]
fn guard_recovery_u3_rust_nested_use_groups_prefix_every_level() {
    let result = extract_checked(
        "src/test.rs",
        "pub use self::sub::{inner::{A, B}, C};\n",
        &hooked("rust", Language::Rust, &["use_declaration"], true),
    );
    assert_eq!(
        import_names(&result),
        ["self::sub::inner::A", "self::sub::inner::B", "self::sub::C"]
    );
}

// Pinned (emitRustUseBindingRefs 5073-5078 with an empty prefix, 5055-5063): a bare `use {…}` list links each item as
// written, and a single-name `use serde;` links the name.
#[test]
fn guard_recovery_u3_rust_bare_use_list_and_single_name_link_as_written() {
    let result = extract_checked(
        "src/test.rs",
        "use {alpha, beta::Gamma};\nuse serde;\n",
        &hooked("rust", Language::Rust, &["use_declaration"], true),
    );
    assert_eq!(import_names(&result), ["alpha", "beta::Gamma", "serde"]);
}

// Pinned (emitPhpUseRefs 5117-5119 `name` fallback, pushPhpUseRef 5165): a global-namespace `use Foo;` has no
// namespace separator and links nothing.
#[test]
fn guard_recovery_u3_php_global_namespace_use_links_nothing() {
    let result = extract_checked(
        "src/test.php",
        "<?php\nuse Foo;\n",
        &hooked("php", Language::Php, &["namespace_use_declaration"], true),
    );
    assert_eq!(import_names(&result), Vec::<&str>::new());
}

// Pinned (pushPhpUseRef 5163): a fully qualified `use \App\User;` drops its leading backslash before splitting.
#[test]
fn guard_recovery_u3_php_rooted_use_drops_the_leading_backslash() {
    let result = extract_checked(
        "src/test.php",
        "<?php\nuse \\App\\User;\n",
        &hooked("php", Language::Php, &["namespace_use_declaration"], true),
    );
    assert_eq!(import_names(&result), ["App::User"]);
}

// Pinned (emitPhpUseRefs 5115-5119): a `use function` clause names its function by the same qualified_name, so it
// links `Namespace::name` too.
#[test]
fn guard_recovery_u3_php_use_function_links_its_qualified_name() {
    let result = extract_checked(
        "src/test.php",
        "<?php\nuse function App\\helper;\n",
        &hooked("php", Language::Php, &["namespace_use_declaration"], true),
    );
    assert_eq!(import_names(&result), ["App::helper"]);
}

// Pinned (emitPhpUseRefs 5115 `find`): only the first clause of `use A\B, C\D;` is read, so one name is linked.
#[test]
fn guard_recovery_u3_php_multi_clause_use_links_only_its_first_clause() {
    let result = extract_checked(
        "src/test.php",
        "<?php\nuse A\\B, C\\D;\n",
        &hooked("php", Language::Php, &["namespace_use_declaration"], true),
    );
    assert_eq!(import_names(&result), ["A::B"]);
}

// Pinned (pushPhpUseRef 5166-5172): the reference sits where the `use` statement starts, not at the name.
#[test]
fn guard_recovery_u3_php_use_reference_sits_at_the_statement() {
    let result = extract_checked(
        "src/test.php",
        "<?php\n  use App\\User;\n",
        &hooked("php", Language::Php, &["namespace_use_declaration"], true),
    );
    assert_eq!(import_refs(&result), [("App::User", 2, 2)]);
}

// Pinned (emitRubyRequireRefs 5143-5151): from a file at the project root, `require_relative 'util'` normalizes to the
// bare `util`, which has no `/` and links nothing; a path that already ends in `.rb` keeps a single suffix.
#[test]
fn guard_recovery_u3_ruby_root_require_relative_is_bare_and_rb_is_not_doubled() {
    let result = extract_checked(
        "main.rb",
        "require_relative 'util'\nrequire 'lib/helper.rb'\n",
        &hooked("ruby", Language::Ruby, &["call"], true),
    );
    assert_eq!(import_names(&result), ["lib/helper.rb"]);
}

// Pinned (emitRubyRequireRefs 5143-5146, path.posix.normalize): `require_relative '../lib/x'` folds the `..` into the
// file's folder.
#[test]
fn guard_recovery_u3_ruby_require_relative_folds_parent_segments() {
    let result = extract_checked(
        "src/app/main.rb",
        "require_relative '../lib/x'\n",
        &hooked("ruby", Language::Ruby, &["call"], true),
    );
    assert_eq!(import_names(&result), ["src/lib/x.rb"]);
}

// Pinned (emitImportBindingRefs 4997-5000: only import_specifier children bind): a comment inside the braces is
// skipped, and both specifiers around it are linked.
#[test]
fn guard_recovery_u3_ts_named_import_skips_a_comment_between_specifiers() {
    let result = extract_checked(
        "src/test.ts",
        "import { A, /* c */ B } from './x';\n",
        &hooked("typescript", Language::Typescript, &["import_statement"], true),
    );
    assert_eq!(import_names(&result), ["A", "B"]);
}

// Pinned (emitRustUseBindingRefs 5064-5072: a group with no path keeps the outer prefix): `use ::{alpha, beta};` links
// each item by its bare name.
#[test]
fn guard_recovery_u3_rust_pathless_use_group_links_bare_names() {
    let result = extract_checked("src/test.rs", "use ::{alpha, beta};\n", &hooked("rust", Language::Rust, &["use_declaration"], true));
    assert_eq!(import_names(&result), ["alpha", "beta"]);
}

// Pinned (emitRubyRequireRefs 5132-5140): only `require` and `require_relative` link, and only a string literal
// argument names a file; `load 'lib/x'` and `require name` link nothing.
#[test]
fn guard_recovery_u3_ruby_other_methods_and_non_literal_requires_link_nothing() {
    let result = extract_checked(
        "src/app/main.rb",
        "load 'lib/x'\nrequire name\n",
        &hooked("ruby", Language::Ruby, &["call"], true),
    );
    assert_eq!(import_names(&result), Vec::<&str>::new());
}
