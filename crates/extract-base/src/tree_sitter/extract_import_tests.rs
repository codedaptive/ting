// codechi:test rit
use super::{
    callable_test_support::CallableFixture, extract_tree_sitter, test_support::*, ExtractorContext,
    ImportHookOutcome, ImportInfo, LanguageHooks,
};
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;
use std::borrow::Cow;
use crate::tree_sitter::WalkSource;

struct ClaimedImport;
impl LanguageHooks for ClaimedImport {
    fn extract_import(
        &self,
        node: Node,
        _statement_source: &WalkSource<'_>,
        ctx: &mut ExtractorContext,
    ) -> ImportHookOutcome {
        ctx.add_ref("hook_target".into(), EdgeKind::Imports, node);
        ImportHookOutcome::Handled(ImportInfo {
            module_name: "module".into(),
            signature: "use module;".into(),
            handled_refs: true,
        })
    }
}
#[test]
fn an_import_hook_can_own_its_references_without_a_duplicate() {
    let result = run(
        "use module::Item;",
        &Config {
            imports: &["use_declaration"],
            hooks: Box::new(ClaimedImport),
            ..Default::default()
        },
    );
    // Pinned (f2b04c92 tree-sitter.ts:4776-4818): `handledRefs` suppresses only the module-name reference (4782);
    // the Rust `use` binding pass (4814-4818, emitRustUseBindingRefs 5050-5104) still links the used path.
    assert_eq!(result.nodes[1].name, "module");
    let names: Vec<&str> = result
        .unresolved_references
        .iter()
        .map(|r| r.reference_name.as_str())
        .collect();
    assert_eq!(names, ["hook_target", "module::Item"]);
    assert!(!names.contains(&"module"));
}
#[test]
fn the_generic_import_fallback_preserves_the_statement_without_inventing_refs() {
    let result = run(
        "use module::Item;",
        &Config {
            imports: &["use_declaration"],
            ..Default::default()
        },
    );
    assert_eq!(result.nodes[1].name, "use module::Item;");
    assert_eq!(
        result.nodes[1].signature.as_deref(),
        Some("use module::Item;")
    );
    assert!(result.unresolved_references.is_empty());
}

struct DeclinesImport;
impl LanguageHooks for DeclinesImport {
    fn extract_import(
        &self,
        _node: Node,
        _statement_source: &WalkSource<'_>,
        _ctx: &mut ExtractorContext,
    ) -> ImportHookOutcome {
        ImportHookOutcome::Declined
    }
}

// Pinned (f2b04c92 src/extraction/tree-sitter.ts:4948-4949): a hook that exists and returns null declined the
// node, so no fallback import is created. The absent-hook case is the guard below and stays green.
#[test]
fn recovery_u3_declined_import_hook_creates_no_import_node() {
    let result = run(
        "use module::Item;",
        &Config {
            imports: &["use_declaration"],
            hooks: Box::new(DeclinesImport),
            ..Default::default()
        },
    );
    assert_eq!(result.nodes.len(), 1);
}

// Absent-hook entry case (pair guard): with no hook the generic statement node is created, the same path the
// fallback test above covers.
#[test]
fn recovery_u3_absent_import_hook_keeps_the_generic_statement_node() {
    let result = run(
        "use module::Item;",
        &Config {
            imports: &["use_declaration"],
            ..Default::default()
        },
    );
    assert_eq!(result.nodes[1].name, "use module::Item;");
}

// Successful-hook entry: the language emitters run only inside the branch where a hook returned info (pinned
// f2b04c92 tree-sitter.ts:4776-4832). `handled_refs` decides whether the module reference is also created.
struct SucceedingImport {
    handled_refs: bool,
}
impl LanguageHooks for SucceedingImport {
    fn extract_import(
        &self,
        _node: Node,
        _statement_source: &WalkSource<'_>,
        _ctx: &mut ExtractorContext,
    ) -> ImportHookOutcome {
        ImportHookOutcome::Handled(ImportInfo {
            module_name: "module".into(),
            signature: "import".into(),
            handled_refs: self.handled_refs,
        })
    }
}

/// Import references in emission order, each paired with its owner node id.
fn import_refs(result: &ExtractionResult) -> Vec<(&str, &str)> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports))
        .map(|r| (r.from_node_id.as_str(), r.reference_name.as_str()))
        .collect()
}

// Pinned (f2b04c92 tree-sitter.ts:4818 call site, emitRustUseBindingRefs 5050-5104): after a successful hook each
// use leaf is linked by its full path in source order; a group's path prefixes its items, `as` links the source
// path, and `self` and `*` link nothing.
#[test]
fn recovery_u3_rust_use_groups_link_each_full_binding_path_in_source_order() {
    let native = native_fixture::Native {
        imports: &["use_declaration"],
        hooks: Box::new(SucceedingImport { handled_refs: true }),
        ..native_fixture::Native::bound("rust", Language::Rust)
    };
    let result = observe::extract_checked(
        "src/test.rs",
        "use std::collections::{HashMap, HashSet};\nuse std::fmt::{self, Display};\nuse crate::a::B as C;\n",
        &native,
    );
    assert_eq!(
        import_refs(&result),
        [
            ("file:src/test.rs", "std::collections::HashMap"),
            ("file:src/test.rs", "std::collections::HashSet"),
            ("file:src/test.rs", "std::fmt::Display"),
            ("file:src/test.rs", "crate::a::B"),
        ]
    );
}

// Pinned (f2b04c92 tree-sitter.ts:4776-4818): the module reference is created before the binding references,
// and only when the hook did not claim it.
#[test]
fn recovery_u3_rust_use_module_reference_precedes_its_bindings() {
    let native = native_fixture::Native {
        imports: &["use_declaration"],
        hooks: Box::new(SucceedingImport { handled_refs: false }),
        ..native_fixture::Native::bound("rust", Language::Rust)
    };
    let result = observe::extract_checked("src/test.rs", "use std::fmt::Display;\n", &native);
    assert_eq!(
        import_refs(&result),
        [
            ("file:src/test.rs", "module"),
            ("file:src/test.rs", "std::fmt::Display"),
        ]
    );
}

// Pinned (f2b04c92 tree-sitter.ts:5050-5104): a wildcard use has no leaf binding and links nothing.
#[test]
fn recovery_u3_rust_wildcard_use_links_no_binding() {
    let native = native_fixture::Native {
        imports: &["use_declaration"],
        hooks: Box::new(SucceedingImport { handled_refs: true }),
        ..native_fixture::Native::bound("rust", Language::Rust)
    };
    let result = observe::extract_checked("src/test.rs", "use crate::m::*;\n", &native);
    assert_eq!(result.nodes.len(), 2);
    assert_eq!(import_refs(&result), Vec::<(&str, &str)>::new());
}

// Pinned (f2b04c92 tree-sitter.ts:4810 call site, emitPyFromImportRefs 5188-5217, alias rule 5178-5187): each
// imported name links its local name in source order; an alias links the alias, the name the resolver keys on.
#[test]
fn recovery_u3_python_from_import_links_each_local_name_in_source_order() {
    let native = native_fixture::Native {
        imports: &["import_from_statement"],
        hooks: Box::new(SucceedingImport { handled_refs: true }),
        ..native_fixture::Native::bound("python", Language::Python)
    };
    let result = observe::extract_checked(
        "src/test.py",
        "from pkg.sub import alpha, beta as b, gamma\n",
        &native,
    );
    assert_eq!(
        import_refs(&result),
        [
            ("file:src/test.py", "alpha"),
            ("file:src/test.py", "b"),
            ("file:src/test.py", "gamma"),
        ]
    );
}

// Pinned (f2b04c92 tree-sitter.ts:4776-4818): the module reference comes before the from-import names.
#[test]
fn recovery_u3_python_from_import_module_reference_precedes_its_names() {
    let native = native_fixture::Native {
        imports: &["import_from_statement"],
        hooks: Box::new(SucceedingImport { handled_refs: false }),
        ..native_fixture::Native::bound("python", Language::Python)
    };
    let result = observe::extract_checked("src/test.py", "from pkg import alpha\n", &native);
    assert_eq!(
        import_refs(&result),
        [
            ("file:src/test.py", "module"),
            ("file:src/test.py", "alpha"),
        ]
    );
}

// Pinned (f2b04c92 tree-sitter.ts:5188-5217): a wildcard from-import has no names to attribute.
#[test]
fn recovery_u3_python_wildcard_from_import_links_no_name() {
    let native = native_fixture::Native {
        imports: &["import_from_statement"],
        hooks: Box::new(SucceedingImport { handled_refs: true }),
        ..native_fixture::Native::bound("python", Language::Python)
    };
    let result = observe::extract_checked("src/test.py", "from pkg import *\n", &native);
    assert_eq!(result.nodes.len(), 2);
    assert_eq!(import_refs(&result), Vec::<(&str, &str)>::new());
}

// Pinned (f2b04c92 tree-sitter.ts:4949): with no successful hook the from-import gets the statement node only; the
// binding emitter is not reached (the default hook is an absent-hook entry, not a successful one).
#[test]
fn recovery_u3_python_absent_from_import_links_no_name_without_a_successful_hook() {
    let native = native_fixture::Native {
        imports: &["import_from_statement"],
        ..native_fixture::Native::bound("python", Language::Python)
    };
    let result = observe::extract_checked("src/test.py", "from pkg import alpha\n", &native);
    assert_eq!(import_refs(&result), Vec::<(&str, &str)>::new());
    assert_eq!(result.nodes[1].name, "from pkg import alpha");
}

// Pinned (f2b04c92 tree-sitter.ts:4948-4949): a declined from-import (hook present, null) creates no node and no
// name; the absent case above keeps its statement node.
#[test]
fn recovery_u3_python_declined_from_import_creates_no_node_and_no_name() {
    let native = native_fixture::Native {
        imports: &["import_from_statement"],
        hooks: Box::new(DeclinesImport),
        ..native_fixture::Native::bound("python", Language::Python)
    };
    let result = observe::extract_checked("src/test.py", "from pkg import alpha\n", &native);
    assert_eq!(result.nodes.len(), 1);
    assert_eq!(import_refs(&result), Vec::<(&str, &str)>::new());
}

// Pinned (f2b04c92 tree-sitter.ts:4844-4880, python import_statement handler, reached with no successful hook):
// each dotted module gets one reference, in source order; an alias keeps the module path.
#[test]
fn recovery_u3_python_import_statement_links_each_dotted_module_in_order() {
    let native = native_fixture::Native {
        imports: &["import_statement"],
        ..native_fixture::Native::bound("python", Language::Python)
    };
    let result = observe::extract_checked("src/test.py", "import os.path, sys as s\n", &native);
    assert_eq!(
        import_refs(&result),
        [
            ("file:src/test.py", "os.path"),
            ("file:src/test.py", "sys"),
        ]
    );
}

fn first_words(text: &str, count: usize) -> String {
    text.split_whitespace()
        .take(count)
        .collect::<Vec<_>>()
        .join(" ")
}

struct ShortSignature {
    as_written: bool,
}
impl LanguageHooks for ShortSignature {
    fn pre_parse<'a>(&self, source: &'a str, _path: &str) -> Cow<'a, str> {
        Cow::Owned(source.replace("type ", "     "))
    }
    fn re_export_as_written(&self, _source: &str) -> bool {
        self.as_written
    }
    fn extract_import(
        &self,
        node: Node,
        _statement_source: &WalkSource<'_>,
        ctx: &mut ExtractorContext,
    ) -> ImportHookOutcome {
        ImportHookOutcome::Handled(ImportInfo {
            module_name: "./x".into(),
            signature: first_words(ctx.walk_source().node_text(node), 2),
            handled_refs: true,
        })
    }
}
fn short_signature_import(as_written: bool) -> ExtractionResult {
    extract_tree_sitter(
        "src/test.ts",
        "export type * from './x';",
        &CallableFixture {
            imports: &["export_statement"],
            hooks: Box::new(ShortSignature { as_written }),
            ..Default::default()
        },
    )
}
#[test]
fn a_re_exported_import_as_written_keeps_the_signature_its_hook_returns() {
    let result = short_signature_import(true);
    assert_eq!(named(&result, "./x").signature.as_deref(), Some("export *"));
}
#[test]
fn a_re_exported_import_from_the_preparsed_source_keeps_the_signature_its_hook_returns() {
    let result = short_signature_import(false);
    assert_eq!(named(&result, "./x").signature.as_deref(), Some("export *"));
}

struct ModuleImport {
    handled_refs: bool,
}
impl LanguageHooks for ModuleImport {
    fn extract_import(
        &self,
        node: Node,
        _statement_source: &WalkSource<'_>,
        ctx: &mut ExtractorContext,
    ) -> ImportHookOutcome {
        ImportHookOutcome::Handled(ImportInfo {
            module_name: "./x".into(),
            signature: ctx.walk_source().node_text(node).into(),
            handled_refs: self.handled_refs,
        })
    }
}
fn module_import(source: &str, language: Language, handled_refs: bool) -> ExtractionResult {
    extract_tree_sitter(
        "src/test.ts",
        source,
        &CallableFixture {
            language,
            imports: &["import_statement"],
            hooks: Box::new(ModuleImport { handled_refs }),
            ..Default::default()
        },
    )
}
fn binding_refs(result: &ExtractionResult) -> Vec<(String, u32, u32)> {
    result
        .unresolved_references
        .iter()
        .filter(|r| {
            r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports) && r.reference_name != "./x"
        })
        .map(|r| (r.reference_name.clone(), r.line, r.column))
        .collect()
}
#[test]
fn an_ordinary_import_hook_gets_each_binding_at_its_local_name() {
    let result = module_import(
        "import Foo, { A, B as C } from './x';\nimport * as NS from './x';",
        Language::Typescript,
        false,
    );
    assert_eq!(
        binding_refs(&result),
        vec![
            ("Foo".to_string(), 1, 7),
            ("A".to_string(), 1, 14),
            ("C".to_string(), 1, 22),
            ("NS".to_string(), 2, 12),
        ]
    );
}
#[test]
fn bindings_are_emitted_for_the_tsjs_family_and_not_for_other_languages() {
    let source = "import Foo, { A } from './x';";
    for language in [
        Language::Typescript,
        Language::Tsx,
        Language::Javascript,
        Language::Jsx,
        Language::Arkts,
    ] {
        let result = module_import(source, language, false);
        assert_eq!(
            binding_refs(&result),
            vec![("Foo".to_string(), 1, 7), ("A".to_string(), 1, 14)]
        );
    }
    let python = module_import(source, Language::Python, false);
    assert!(binding_refs(&python).is_empty());
}
#[test]
fn a_side_effect_import_keeps_only_its_module_reference() {
    let result = module_import("import './x';", Language::Typescript, false);
    let imports: Vec<&str> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports))
        .map(|r| r.reference_name.as_str())
        .collect();
    assert_eq!(imports, ["./x"]);
}
#[test]
fn a_hook_that_claims_the_module_reference_keeps_the_binding_references() {
    let result = module_import("import Foo, { A } from './x';", Language::Typescript, true);
    assert_eq!(
        binding_refs(&result),
        vec![("Foo".to_string(), 1, 7), ("A".to_string(), 1, 14)]
    );
    assert!(!result
        .unresolved_references
        .iter()
        .any(|r| r.reference_name == "./x"));
}

struct StatementImport;
impl LanguageHooks for StatementImport {
    fn pre_parse<'a>(&self, source: &'a str, _path: &str) -> Cow<'a, str> {
        Cow::Owned(source.replace("type ", "     "))
    }
    fn re_export_as_written(&self, _source: &str) -> bool {
        true
    }
    fn extract_import(
        &self,
        node: Node,
        statement_source: &WalkSource<'_>,
        ctx: &mut ExtractorContext,
    ) -> ImportHookOutcome {
        ImportHookOutcome::Handled(ImportInfo {
            module_name: first_words(ctx.walk_source().node_text(node), 2),
            signature: first_words(statement_source.node_text(node), 3),
            handled_refs: true,
        })
    }
}
#[test]
fn an_import_hook_receives_the_as_written_statement_beside_the_preparsed_source() {
    let result = extract_tree_sitter(
        "src/test.ts",
        "export type * from './x';",
        &CallableFixture {
            imports: &["export_statement"],
            hooks: Box::new(StatementImport),
            ..Default::default()
        },
    );
    assert_eq!(
        named(&result, "export *").signature.as_deref(),
        Some("export type *")
    );
}

// Pinned (f2b04c92 tree-sitter.ts:4825, emitPhpUseRefs 5114-5120, pushPhpUseRef 5162-5173): after a successful hook
// a PHP `use` links its qualified name as `Namespace::Name`, one reference per declaration in source order.
#[test]
fn recovery_u3_php_use_links_each_qualified_name_with_its_namespace_in_order() {
    let native = native_fixture::Native {
        imports: &["namespace_use_declaration"],
        hooks: Box::new(SucceedingImport { handled_refs: true }),
        ..native_fixture::Native::bound("php", Language::Php)
    };
    let result = observe::extract_checked(
        "src/test.php",
        "<?php\nuse App\\Models\\User;\nuse App\\Models\\Admin as A;\n",
        &native,
    );
    assert_eq!(
        import_refs(&result),
        [
            ("file:src/test.php", "App\\Models::User"),
            ("file:src/test.php", "App\\Models::Admin"),
        ]
    );
}

// Pinned (f2b04c92 tree-sitter.ts:4921-4946, PHP grouped handler, reached with no successful hook): each clause
// creates one import and one reference, `Prefix::Name`, in source order.
#[test]
fn recovery_u3_php_grouped_use_links_each_clause_without_a_hook() {
    let native = native_fixture::Native {
        imports: &["namespace_use_declaration"],
        ..native_fixture::Native::bound("php", Language::Php)
    };
    let result = observe::extract_checked(
        "src/test.php",
        "<?php\nuse App\\{User, Mailer};\n",
        &native,
    );
    assert_eq!(
        import_refs(&result),
        [
            ("file:src/test.php", "App::User"),
            ("file:src/test.php", "App::Mailer"),
        ]
    );
}

// Pinned (tree-sitter.ts:4921-4946): a grouped clause with an alias links its source name, because the grouped
// handler takes the first `name` child, the one before `as`.
#[test]
fn recovery_u3_php_grouped_alias_links_the_source_name() {
    let native = native_fixture::Native {
        imports: &["namespace_use_declaration"],
        ..native_fixture::Native::bound("php", Language::Php)
    };
    let result = observe::extract_checked(
        "src/test.php",
        "<?php\nuse App\\{User as U, Mailer};\n",
        &native,
    );
    assert_eq!(
        import_refs(&result),
        [
            ("file:src/test.php", "App::User"),
            ("file:src/test.php", "App::Mailer"),
        ]
    );
}

// Pinned (f2b04c92 tree-sitter.ts:4831-4833, emitRubyRequireRefs 5131-5159; importTypes ['call'] in
// languages/ruby.ts): after a successful hook on a call, a path links `path.rb`; require_relative resolves against
// the file's folder; a bare gem or stdlib name links nothing.
#[test]
fn recovery_u3_ruby_require_links_path_requires_and_skips_bare_names() {
    let native = native_fixture::Native {
        imports: &["call"],
        hooks: Box::new(SucceedingImport { handled_refs: true }),
        ..native_fixture::Native::bound("ruby", Language::Ruby)
    };
    let result = observe::extract_checked(
        "src/app/main.rb",
        "require 'lib/helper'\nrequire 'json'\nrequire_relative 'util'\n",
        &native,
    );
    assert_eq!(
        import_refs(&result),
        [
            ("file:src/app/main.rb", "lib/helper.rb"),
            ("file:src/app/main.rb", "src/app/util.rb"),
        ]
    );
}

// Pinned (f2b04c92 tree-sitter.ts:4883-4919, Go handler, reached with no successful hook): each import spec of a
// grouped import creates one reference named by its path without quotes, in source order.
#[test]
fn recovery_u3_go_grouped_imports_link_one_reference_per_spec_without_a_hook() {
    let native = native_fixture::Native {
        imports: &["import_declaration"],
        ..native_fixture::Native::bound("go", Language::Go)
    };
    let result = observe::extract_checked(
        "src/test.go",
        "package m\n\nimport (\n\t\"fmt\"\n\t\"os\"\n)\n",
        &native,
    );
    assert_eq!(
        import_refs(&result),
        [
            ("file:src/test.go", "fmt"),
            ("file:src/test.go", "os"),
        ]
    );
}

// Pinned quirk (f2b04c92 tree-sitter.ts:4776-4826: the successful branch returns before the grouped handler at
// 4921): with a successful hook, emitPhpUseRefs reads only direct namespace_use_clause children, and a grouped use
// keeps its clauses under namespace_use_group. So a grouped use links no name, and only the hook's module node is
// created.
#[test]
fn recovery_u3_php_grouped_use_under_a_successful_hook_links_nothing() {
    let native = native_fixture::Native {
        imports: &["namespace_use_declaration"],
        hooks: Box::new(SucceedingImport { handled_refs: true }),
        ..native_fixture::Native::bound("php", Language::Php)
    };
    let result = observe::extract_checked(
        "src/test.php",
        "<?php\nuse App\\{User, Mailer};\n",
        &native,
    );
    assert_eq!(import_refs(&result), Vec::<(&str, &str)>::new());
    assert_eq!(result.nodes.len(), 2);
    assert_eq!(result.nodes[1].name, "module");
}

// Pinned (tree-sitter.ts visitNode export_statement with a `source` field, 1961-1975; emitReExportRefs 5022-5039): a
// TS re-export links each named export by its `name` field, not its alias, in source order; `default` links nothing,
// and `export * from` names no binding.
#[test]
fn recovery_u3_ts_reexport_links_each_named_export_by_its_source_name() {
    // The import kinds are the pinned TypeScript ones (languages/typescript.ts:208). Listing `export_statement` there
    // would send the statement down the import branch of visitNode (tree-sitter.ts:1946-1948), which comes first in
    // the chain, and the re-export branch that links the names would never run.
    let result = extract_tree_sitter(
        "src/test.ts",
        "export { A, B as C, default } from './x';\nexport * from './y';\n",
        &CallableFixture {
            imports: &["import_statement"],
            hooks: Box::new(ModuleImport { handled_refs: false }),
            ..Default::default()
        },
    );
    assert_eq!(
        binding_refs(&result),
        vec![("A".to_string(), 1, 9), ("B".to_string(), 1, 12)]
    );
}

use crate::tree_sitter::members_types::native_fixture;
use crate::tree_sitter::members_types::observe;
