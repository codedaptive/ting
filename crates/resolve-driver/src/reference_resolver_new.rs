//! `ReferenceResolver::new`.

use crate::reference_resolver::ReferenceResolver;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use resolve_cpp_headers::CMacroRenameMemo;
use resolve_cpp_templates::CppBaseMemo;
use resolve_cpp_headers::CppIncluderMemo;
use resolve_cpp_macros::CppMacroMemo;
use resolve_cpp_templates::CppTemplateMemo;
use resolve_cpp_using::CppUsingMemo;
use resolve_frameworks::FrameworkRegistry;
use resolve_name_memo::ExactNameMemo;
use resolve_lua::LuaMemo;
use resolve_go_memo::GoMemo;
use resolve_pascal_outline::PascalMemo;
use resolve_rust_context::RustMemo;
use resolve_swift_paths::SwiftMemo;
use ::resolve_base::type_parameters::TypeParameterMemo;
use std::sync::Mutex;
use ::resolve_base::driver::ImportStrategy;

impl<'a> ReferenceResolver<'a> {
    /// A resolver over `ctx` with the detected built-in frameworks; add imports with
    /// `with_imports`.
    pub fn new(ctx: &'a dyn ResolutionContext) -> Self {
        let mut resolver = ReferenceResolver {
            ctx,
            run: 0,
            imports: None,
            type_parameters: TypeParameterMemo::default(),
            cpp_templates: CppTemplateMemo::default(),
            cpp_usings: CppUsingMemo::default(),
            cpp_bases: CppBaseMemo::default(),
            c_macro_renames: CMacroRenameMemo::default(),
            cpp_includers: CppIncluderMemo::default(),
            cpp_macros: CppMacroMemo::default(),
            swift: SwiftMemo::default(),
            rust: RustMemo::default(),
            exact: ExactNameMemo::default(),
            go: GoMemo::default(),
            pascal: PascalMemo::default(),
            lua: LuaMemo::default(),
            type_imports: JsImportResolver::new(),
            razor_usings: Mutex::default(),
            frameworks: FrameworkRegistry::default(),
            detected_frameworks: Vec::new(),
            frameworks_by_language: Default::default(),
        };
        resolver.initialize();
        resolver
    }
}

impl<'a> ReferenceResolver<'a> {
    /// Adds the import strategy: it is asked before name matching, and its answers (and `admits`) feed the same
    /// confidence ranking.
    pub fn with_imports(mut self, imports: &'a dyn ImportStrategy) -> Self {
        self.imports = Some(imports);
        self
    }
}

impl ReferenceResolver<'_> {
    /// Configure the project-owned framework registry.
    pub fn with_frameworks(mut self, frameworks: FrameworkRegistry) -> Self {
        self.frameworks = frameworks;
        self.initialize();
        self
    }
}
