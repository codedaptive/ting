//! Borrow each language rule for the duration of a search.
use crate::ReferenceResolver;
use resolve_cpp_using::CppDeclaredMemos;
use resolve_go_memo::GoMemo;
use resolve_language_api::LanguageResolver;
use resolve_name_memo::ExactNameMemo;
use resolve_scope_data::RustMemo;
use resolve_type_memo::SwiftMemo;

impl ReferenceResolver<'_> {
    /// Visit the registered resolvers with this run's shared caches.
    pub fn with_languages<T>(&self, visit: impl FnOnce(&[&dyn LanguageResolver]) -> T) -> T {
        let cpp = CppDeclaredMemos {
            templates: &self.cpp_templates,
            usings: &self.cpp_usings,
            bases: &self.cpp_bases,
            renames: &self.c_macro_renames,
            includers: &self.cpp_includers,
            macros: &self.cpp_macros,
            imports: &self.type_imports,
        };
        with_languages(&self.swift, &self.rust, &self.exact, &self.go, cpp, visit)
    }
}

pub(crate) fn with_languages<T>(
    swift: &SwiftMemo, rust: &RustMemo, exact: &ExactNameMemo, go: &GoMemo,
    cpp: CppDeclaredMemos<'_>, visit: impl FnOnce(&[&dyn LanguageResolver]) -> T,
) -> T {
    let imports = cpp.imports;
    let languages: &[&dyn LanguageResolver] = &[
        &resolve_php_receiver::PhpResolver { swift, exact },
        &resolve_csharp_receiver::CsharpResolver { swift, exact },
        &resolve_lua_receiver::LuaResolver,
        &resolve_jvm_receiver::JvmResolver { swift, exact },
        &resolve_dart_members::DartResolver { exact },
        &resolve_rust_receivers::RustResolver { rust, swift },
        &resolve_cfml::CfmlResolver(exact),
        &resolve_swift_labels::SwiftResolver(swift),
        &resolve_pascal_calls::PascalResolver,
        &resolve_ruby_scope::RubyResolver { memo: &exact.ruby },
        &resolve_vbnet::VbResolver,
        &resolve_objc::ObjcResolver { swift },
        &resolve_go_calls::GoResolver { go },
        &resolve_python_attributes::PythonResolver { swift, exact },
        &resolve_ts_fields::ScriptResolver { exact, swift, imports },
        &resolve_qualified::FuzzyNames,
        &resolve_qualified::ErlangResolver,
        &resolve_cpp_receiver::CppResolver(cpp),
    ];
    visit(languages)
}
