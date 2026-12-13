//! Real discovery/extraction -> Vue Router resolution -> persisted Store graph outcomes.
//! Pinned fork4fdda779 vue-router.test.ts routed/admin/vben fixtures; recorded.json is one more app beside the fork's
//! fixtures.
//! Excludes router-link synthesis (:275), Nuxt pages (:440), and buildScreens/UI-server (outside Tessera's scope).
//! These graph outcomes are not a stand-in for the excluded Screens assertion.

use crate::promoted_rits::fixture;

use ::shared_model::{EdgeKind, Node, NodeKind, ReferenceKind};
use fixture::Indexed;

fn indexed(label: &str, files: &str) -> Indexed {
    let index = Indexed::from_json(label, files);
    assert_eq!(index.store.counts().unwrap().pending_references, 0);
    index
}

fn routes(index: &Indexed) -> Vec<Node> {
    index
        .store
        .all_files()
        .unwrap()
        .into_iter()
        .flat_map(|file| index.store.nodes_by_file(&file.path).unwrap())
        .filter(|node| node.kind == NodeKind::Route)
        .collect()
}

fn route_names(index: &Indexed) -> Vec<String> {
    let mut names: Vec<_> = routes(index).into_iter().map(|node| node.name).collect();
    names.sort();
    names
}

fn route(index: &Indexed, name: &str) -> Node {
    let mut found: Vec<_> = routes(index)
        .into_iter()
        .filter(|node| node.name == name)
        .collect();
    assert_eq!(found.len(), 1, "one real extracted route {name}: {found:?}");
    found.pop().unwrap()
}

fn binding(index: &Indexed, name: &str, kind: EdgeKind, file: &str, layout: bool) {
    let edges = index
        .store
        .edges_out(&route(index, name).id, &[kind])
        .unwrap();
    assert_eq!(edges.len(), 1, "{name} {kind:?}: {edges:?}");
    let node = index.store.node_by_id(&edges[0].target).unwrap().unwrap();
    assert_eq!(
        (node.file_path.as_str(), node.kind),
        (file, NodeKind::Component)
    );
    let meta = edges[0]
        .metadata
        .as_ref()
        .expect("persisted framework metadata");
    assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.95));
    assert_eq!(
        meta.get("resolvedBy").and_then(|v| v.as_str()),
        Some("framework")
    );
    assert_eq!(
        meta.get("layout").and_then(|v| v.as_bool()),
        layout.then_some(true)
    );
}

fn navigation(
    index: &Indexed,
    file: &str,
    caller: &str,
    expected: &[(&str, &str, &str, Option<&str>)],
) {
    let edges = index.outgoing(file, caller, EdgeKind::Navigates);
    let mut actual = Vec::new();
    for (edge, node) in &edges {
        assert_eq!(node.kind, NodeKind::Route);
        assert_eq!(node.id, route(index, &node.name).id);
        let meta = edge
            .metadata
            .as_ref()
            .expect("persisted navigation metadata");
        assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.95));
        assert_eq!(
            meta.get("resolvedBy").and_then(|v| v.as_str()),
            Some("framework")
        );
        actual.push((
            node.name.as_str(),
            meta.get("href")
                .and_then(|v| v.as_str())
                .expect("literal href"),
            meta.get("navMethod")
                .and_then(|v| v.as_str())
                .expect("navigation verb"),
            meta.get("by").and_then(|v| v.as_str()),
        ));
    }
    actual.sort();
    let mut expected = expected.to_vec();
    expected.sort();
    assert_eq!(actual, expected, "{file}:{caller}");
}

fn parked_navigation(index: &Indexed, file: &str, caller: &str, reference: &str) {
    let node = index.named(file, caller);
    let refs = index
        .store
        .references_from(&node.id, &[ReferenceKind::Edge(EdgeKind::Calls)])
        .unwrap();
    assert!(refs.iter().any(|r| r.reference_name == reference && r.file_path.as_deref() == Some(file)),
        "negative premise: a real failed Calls reference {reference} from {caller}, not missing extraction: {refs:?}");
    assert!(index.outgoing(file, caller, EdgeKind::Navigates).is_empty());
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_vue_routes_bind_each_lazy_view_as_a_component_not_a_js_namesake", || {
        let index = indexed("vue-routed-bindings-14330", include_str!("routed.json"));
        assert_eq!(
            route_names(&index),
            [
                "/",
                "/login",
                "/profile/:username",
                "/register",
                "/settings"
            ]
        );
        assert_eq!(
            index.named("src/store/login.js", "Login").kind,
            NodeKind::Function
        );
        for (name, file) in [
            ("/", "src/views/Home.vue"),
            ("/login", "src/views/Login.vue"),
            ("/register", "src/views/Register.vue"),
            ("/settings", "src/views/Settings.vue"),
            ("/profile/:username", "src/views/Profile.vue"),
        ] {
            binding(&index, name, EdgeKind::Calls, file, false);
        }
    }),
    ("rit_vue_named_push_from_real_sfc_functions_reaches_home_and_parameterized_profile_routes", || {
        let index = indexed("vue-routed-names-14330", include_str!("routed.json"));
        navigation(
            &index,
            "src/views/Login.vue",
            "submit",
            &[("/", "home", "push", Some("name"))],
        );
        navigation(
            &index,
            "src/views/Settings.vue",
            "save",
            &[("/profile/:username", "profile", "push", Some("name"))],
        );
    }),
    ("rit_vue_push_path_object_ignores_query_for_target_selection_and_has_no_name_marker", || {
        let index = indexed("vue-routed-object-path-14330", include_str!("routed.json"));
        navigation(
            &index,
            "src/views/Home.vue",
            "goTo",
            &[("/", "/", "push", None)],
        );
    }),
    ("rit_vue_unknown_local_destination_and_array_push_are_real_references_not_navigation", || {
        let index = indexed("vue-routed-negatives-14330", include_str!("routed.json"));
        assert_eq!(
            route(&index, "/login").name,
            "/login",
            "array push names a real route decoy"
        );
        parked_navigation(&index, "src/views/Settings.vue", "bail", "router.push");
        parked_navigation(&index, "src/utils/trail.js", "trail", "paths.push");
    }),
    ("rit_vue_element_admin_named_tables_compose_children_bind_views_and_layouts_and_navigate_by_name", || {
        let index = indexed("vue-admin-14330", include_str!("admin.json"));
        assert_eq!(
            route_names(&index),
            ["/dashboard", "/login", "/table/complex-table"]
        );
        binding(
            &index,
            "/dashboard",
            EdgeKind::Calls,
            "src/views/dashboard/index.vue",
            false,
        );
        binding(
            &index,
            "/login",
            EdgeKind::Calls,
            "src/views/login/index.vue",
            false,
        );
        binding(
            &index,
            "/table/complex-table",
            EdgeKind::Calls,
            "src/views/table/complex-table.vue",
            false,
        );
        binding(
            &index,
            "/table/complex-table",
            EdgeKind::References,
            "src/layout/index.vue",
            true,
        );
        // The exact route set also excludes the redirect-only frames `/` and `/table`, and wildcard `*`.
        let nav = index.edges("src/views/login/index.vue", EdgeKind::Navigates);
        assert_eq!(
            nav.len(),
            1,
            "Options API method produced one navigation: {nav:?}"
        );
        assert_eq!(nav[0].1.id, route(&index, "/dashboard").id);
        let meta = nav[0]
            .0
            .metadata
            .as_ref()
            .expect("persisted named navigation");
        assert_eq!(meta.get("href").and_then(|v| v.as_str()), Some("Dashboard"));
        assert_eq!(meta.get("navMethod").and_then(|v| v.as_str()), Some("push"));
        assert_eq!(meta.get("by").and_then(|v| v.as_str()), Some("name"));
        assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.95));
        assert_eq!(
            meta.get("resolvedBy").and_then(|v| v.as_str()),
            Some("framework")
        );
    }),
    ("rit_vue_vben_typed_nested_route_binds_an_aliased_index_component_in_its_app", || {
        let index = indexed("vue-vben-14330", include_str!("vben.json"));
        assert_eq!(route_names(&index), ["/dashboard/analytics"]);
        binding(
            &index,
            "/dashboard/analytics",
            EdgeKind::Calls,
            "apps/web/src/views/dashboard/analytics/index.vue",
            false,
        );
    }),
    ("rit_vue_recorded_app_keeps_route_identity_and_resolves_named_dynamic_and_replace_destinations", || {
        let index = indexed(
            "vue-recorded-destinations-14330",
            include_str!("recorded.json"),
        );
        assert_eq!(
            route_names(&index),
            ["/", "/admin/users", "/login", "/profile/:username"]
        );
        for (name, id) in [
            ("/", "route:src/router/index.ts:6:/:vue"),
            ("/login", "route:src/router/index.ts:7:/login:vue"),
            (
                "/profile/:username",
                "route:src/router/index.ts:8:/profile/:username:vue",
            ),
            (
                "/admin/users",
                "route:src/router/index.ts:14:/admin/users:vue",
            ),
        ] {
            assert_eq!(route(&index, name).id, id);
        }
        navigation(
            &index,
            "src/views/Home.vue",
            "go",
            &[("/login", "login", "push", Some("name"))],
        );
        navigation(
            &index,
            "src/views/Home.vue",
            "toProfile",
            &[("/profile/:username", "/profile/alice", "push", None)],
        );
        navigation(
            &index,
            "src/views/Home.vue",
            "toUsers",
            &[("/admin/users", "/admin/users", "replace", None)],
        );
        parked_navigation(&index, "src/views/Home.vue", "toNowhere", "router.push");
        binding(&index, "/", EdgeKind::Calls, "src/views/Home.vue", false);
        binding(
            &index,
            "/profile/:username",
            EdgeKind::Calls,
            "src/views/Profile.vue",
            false,
        );
        binding(
            &index,
            "/admin/users",
            EdgeKind::References,
            "src/layout/Layout.vue",
            true,
        );
    }),
    ("rit_vue_ternary_navigation_persists_both_route_targets_with_their_own_href", || {
        let index = indexed("vue-recorded-ternary-14330", include_str!("recorded.json"));
        navigation(
            &index,
            "src/views/Login.vue",
            "done",
            &[("/", "/", "push", None), ("/login", "/login", "push", None)],
        );
    }),
];
