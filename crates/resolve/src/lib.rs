//! Reference resolution drivers, name matching, language-specific strategies and callback-edge synthesis, and the
//! public reads `module_path` and `workspace_unit`.

pub mod driver {
    pub mod go {
        pub use resolve_go_memo::GoMemo;
    }
    pub use resolve_driver::ReferenceResolver;
}
pub mod frameworks {
    pub mod applicable_frameworks {
        pub use resolve_frameworks::applicable_frameworks;
    }
    pub mod extract_frameworks {
        pub use resolve_frameworks::extract_frameworks;
    }
    pub mod resolving_frameworks {
        pub use resolve_frameworks::resolving_frameworks;
    }
    pub use resolve_framework_api::{FrameworkExtractionResult, FrameworkResolver};
    pub use resolve_frameworks::{
        applicable_frameworks, extract_frameworks, resolving_frameworks, FrameworkRegistry,
    };
}
pub mod name_match {
    pub mod match_by_qualified_name {
        pub use resolve_qualified::match_by_qualified_name;
    }
    pub mod match_reference {
        pub use resolve_matching::match_reference;
    }
    pub use resolve_exact::match_by_exact_name;
    pub use resolve_matching::{gate_language_match, match_reference};
    pub use resolve_name_memo::ExactNameMemo;
    pub use resolve_qualified::{match_by_qualified_name, match_class_method};
    pub use resolve_rank::prefer_call_site_file;
    pub use resolve_standard_methods::is_std_method_name;
}
pub mod objc {
    pub use resolve_objc::{objc_call_shape, ObjcShape, ObjcSite};
}
pub mod rust {
    pub use resolve_rust_context::RustMemo;
    pub use resolve_rust_roots::workspace_crate_map;
}
pub mod store_driver {
    pub mod resolve_store_references {
        pub use resolve_store_driver::resolve_store_references;
    }
    pub mod resolve_store_references_in_files_with_progress {
        pub use resolve_store_driver::resolve_store_references_in_files_with_progress;
    }
    pub mod resolve_store_references_parallel {
        pub use resolve_store_parallel::resolve_store_references_parallel;
    }
    pub mod resolve_store_references_with_progress {
        pub use resolve_store_driver::resolve_store_references_with_progress;
    }
    pub use resolve_store_driver::{
        resolve_store_references, resolve_store_references_in_files_with_progress,
        resolve_store_references_with_progress, ParallelResolve,
    };
    pub use resolve_store_parallel::resolve_store_references_parallel;
    pub use resolve_store_results::StoreResolution;
}
pub mod swift {
    pub mod call_shape {
        pub use resolve_swift_call_shape::{read_swift_call, SwiftCall, SwiftCallKind, SwiftCallSite};
    }
    pub mod module {
        pub use resolve_swift_module::{swift_module, swift_module_identity, swift_module_name, ModuleOf};
    }
    pub mod type_visibility {
        pub use resolve_swift_calls::{
            gate_swift_type_target, is_swift_type_call, resolve_swift_qualified_supertype, resolve_swift_type_call,
            resolve_swift_type_path_call, swift_extended_conformances, swift_type_qualified_call_edges,
            swift_unresolved_type_member_edges,
        };
        pub use resolve_swift_paths::{declares_extension, is_swift_type_path_call, SwiftMemo};
    }
}
pub mod synthesis {
    pub mod interface {
        pub use resolve_interface::interface_override_edges;
    }
    pub mod jsx {
        pub use resolve_jsx_candidates::is_jsx_child_candidate;
        pub use resolve_jsx_files::imported_tag_modules;
        pub use resolve_jsx_tags::jsx_child_edges;
    }
    pub mod jsx_code {
        pub use resolve_jsx_code::jsx_code;
    }
    pub mod js_code_binds_name {
        pub use resolve_js_code_binds_name::js_code_binds_name;
    }
    pub mod react_component {
        pub use resolve_react_components::{
            declared_component, exported_component, lazy_value_modules, DeclaredComponent,
        };
        pub use resolve_react_loaders::wrapped_component_name;
    }
    pub mod mybatis {
        pub use resolve_mybatis::mybatis_java_xml_edges;
    }
    pub mod pascal_form {
        pub use resolve_pascal_form::pascal_form_edges;
    }
    pub mod sveltekit {
        pub use resolve_sveltekit::{sveltekit_link_edges, sveltekit_load_edges, sveltekit_page_component_edges};
    }
    pub mod test_request {
        pub use resolve_test_request::{has_test_request_pattern, test_request_edges};
    }
    pub use resolve_const_alias::alias_may_name;
    pub use resolve_jsx_candidates::is_jsx_child_candidate;
    pub use resolve_synthesis::{
        file_opens_synthesis, has_synthesis_pattern, refresh_synthesis, synth_passes, synthesis_due,
        synthesis_inputs, synthesize_callback_edges, synthesize_store, write_synthesized_edges,
    };
    pub use resolve_synthesis_graph::{
        enclosing_fn, is_manual_mock_hidden_from, is_manual_mock_path, make_line_at, StoreSynthesisGraph, SynthPass,
        SynthesisGraph, MAX_CALLBACKS_PER_CHANNEL, SYNTHESIS_PENDING_KEY,
    };
}
pub use resolve_paths::{module_path, workspace_unit};
pub use resolve_rust_layout::ModulePath;
