//! Fifteen framework resolvers in fork discovery order (fork frameworks/index.ts:50,59,61,66,68,76,79,82,84,86-90,102,104).

use resolve_framework_aspnet::AspnetFramework;
use resolve_framework_astro::AstroFramework;
use resolve_framework_cics::CicsFramework;
use resolve_framework_express::ExpressFramework;
use resolve_framework_go::GoFramework;
use resolve_framework_rust::RustFramework;
use resolve_framework_spring::SpringFramework;
use resolve_framework_svelte::SvelteFramework;
use resolve_framework_sveltekit_router::SveltekitRouterFramework;
use resolve_framework_swift::SwiftuiFramework;
use resolve_framework_swift::UikitFramework;
use resolve_framework_swift::VaporFramework;
use resolve_framework_swift_objc::SwiftObjcFramework;
use resolve_framework_terraform::TerraformFramework;
use resolve_framework_navigation::VueRouterFramework;
use crate::framework_registry::FrameworkRegistry;
use std::sync::Arc;

impl Default for FrameworkRegistry {
    fn default() -> Self {
        Self {
            resolvers: vec![
                Arc::new(ExpressFramework),
                Arc::new(SvelteFramework),
                Arc::new(SveltekitRouterFramework::default()),
                Arc::new(VueRouterFramework::default()),
                Arc::new(AstroFramework),
                Arc::new(SpringFramework),
                Arc::new(GoFramework),
                Arc::new(RustFramework),
                Arc::new(AspnetFramework),
                Arc::new(SwiftuiFramework),
                Arc::new(UikitFramework),
                Arc::new(VaporFramework),
                Arc::new(SwiftObjcFramework::default()),
                Arc::new(CicsFramework::default()),
                Arc::new(TerraformFramework),
            ],
        }
    }
}
