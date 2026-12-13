use super::*;

#[test]
fn framework_dispatch() {
    run(&[
        frameworks_rust::routes::CASES,
        frameworks_rust::lookup::CASES,
        frameworks_rust::chains::CASES,
        frameworks_rust_routes::CASES,
        frameworks_rust_scope::CASES,
        frameworks_registry::detection::CASES,
        frameworks_registry::caches::CASES,
        frameworks_registry::ranking::CASES,
        frameworks_registry::claims::CASES,
        frameworks_registry::families::CASES,
        frameworks_registry::languages::CASES,
        frameworks_registry::imports::CASES,
        frameworks_registry::scope::CASES,
        frameworks_registry::visibility::CASES,
        frameworks_registry::receivers::CASES,
    ]);
}

#[test]
fn framework_routes() {
    run(&[
        promoted_rits::framework_routes::CASES,
        spring_astro_rits::astro::CASES,
        spring_astro_rits::detection::CASES,
        spring_astro_rits::spring::CASES,
        sveltekit_navigation::CASES,
        vue_router_rits::CASES,
    ]);
}

#[test]
fn swift_and_objective_c_bridge() {
    run(&[
        frameworks_bridge::detection::CASES,
        frameworks_bridge::candidates::CASES,
        frameworks_bridge::exposure::CASES,
        frameworks_bridge::selectors::CASES,
        frameworks_bridge::attributes::CASES,
        frameworks_bridge::protocols::CASES,
        frameworks_bridge::driver::CASES,
        frameworks_bridge::persistence::CASES,
        frameworks_swift::detection::CASES,
        frameworks_swift::suffixes::CASES,
        frameworks_swift::visibility::CASES,
        frameworks_swift::access::CASES,
        frameworks_vapor::routes::CASES,
        frameworks_vapor::handlers::CASES,
        frameworks_vapor::closures::CASES,
        swift_call_shape::CASES,
        swift_enum_case_calls::CASES,
        swift_external_member_ref::CASES,
        swift_qualified_inheritance::CASES,
        swift_static_calls::receivers::CASES,
        swift_static_calls::qualified::CASES,
        swift_static_calls::modules::CASES,
        swift_std_method_calls::CASES,
        swift_try_initialized_locals::CASES,
        swift_type_path_calls::CASES,
        swift_type_visibility::CASES,
        swift_wrapped_call_receivers::CASES,
    ]);
}
