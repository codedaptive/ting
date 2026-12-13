//! `ReferenceResolver`: resolves unresolved references against a `ResolutionContext`.

use ::resolve_base::driver::import_strategy::ImportStrategy;
use resolve_cpp_headers::CMacroRenameMemo;
use resolve_cpp_templates::CppBaseMemo;
use resolve_cpp_headers::CppIncluderMemo;
use resolve_cpp_macros::CppMacroMemo;
use resolve_cpp_templates::CppTemplateMemo;
use resolve_cpp_using::CppUsingMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use resolve_frameworks::FrameworkRegistry;
use resolve_framework_api::FrameworkResolver;
use resolve_name_memo::ExactNameMemo;
use resolve_lua::LuaMemo;
use resolve_go_memo::GoMemo;
use resolve_pascal_outline::PascalMemo;
use resolve_rust_context::RustMemo;
use resolve_swift_paths::SwiftMemo;
use ::resolve_base::type_parameters::TypeParameterMemo;
use ::shared::Language;
use std::{cell::RefCell, collections::HashMap, sync::{Arc, Mutex}};

/// The resolution driver: reads the graph, owns a framework registry and optionally uses an import
/// strategy. `new` detects built-in frameworks; `with_frameworks` replaces that registry and
/// redetects. Add imports with `with_imports`, then call `resolve_all` and `create_edges`. The name
/// matcher keeps its own import resolver for the run (`type_imports`), with the project
/// configuration it loads; `clear_caches` replaces it.
pub struct ReferenceResolver<'a> {
    pub(crate) ctx: &'a dyn ResolutionContext,
    /// This resolver's run id (`next_run_id`), entered by `resolve_one`; the per-thread memos of
    /// the run (`RunLruMemo`) answer only within it, and `clear_caches` takes a new one.
    pub(crate) run: u64,
    pub(crate) imports: Option<&'a dyn ImportStrategy>,
    pub(crate) type_parameters: TypeParameterMemo,
    pub(crate) cpp_templates: CppTemplateMemo,
    pub(crate) cpp_usings: CppUsingMemo,
    pub(crate) cpp_bases: CppBaseMemo,
    pub(crate) c_macro_renames: CMacroRenameMemo,
    pub(crate) cpp_includers: CppIncluderMemo,
    pub(crate) cpp_macros: CppMacroMemo,
    pub(crate) swift: SwiftMemo,
    pub(crate) rust: RustMemo,
    pub(crate) exact: ExactNameMemo,
    pub(crate) go: GoMemo,
    /// The Pascal scope rules' memos for the run: the parenless matcher's and the call gate's (see
    /// `resolve_one`).
    pub(crate) pascal: PascalMemo,
    /// The Lua rules' memos for the run: the project's Lua and Luau files and the require-alias
    /// module members.
    pub(crate) lua: LuaMemo,
    /// The name matcher's own import resolver for typed JS calls, kept for the run as the fork
    /// keeps its config on the resolver (index.ts:461, :485).
    pub(crate) type_imports: JsImportResolver,
    /// Per Razor file, the `@using` namespaces in scope for it, read once for the run as the fork's
    /// `razorUsingsCache` (index.ts:385, :3909-3927); read by `resolve_razor_using`.
    pub(crate) razor_usings: Mutex<HashMap<String, Arc<Vec<String>>>>,
    pub(crate) frameworks: FrameworkRegistry,
    pub(crate) detected_frameworks: Vec<Arc<dyn FrameworkResolver>>,
    pub(crate) frameworks_by_language: RefCell<HashMap<Language, Vec<Arc<dyn FrameworkResolver>>>>,
}
