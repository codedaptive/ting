use super::{assert_framework_edge, fixture::Indexed, ASTRO_FILES};
use ::shared_model::{EdgeKind, Language, NodeKind};

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_astro_index_routes_bind_own_page_components_and_endpoint_and_exclude_draft", || {
        let index = Indexed::new("rit-astro-pages", ASTRO_FILES);
        let mut routes = index.store.nodes_by_kind(NodeKind::Route).unwrap();
        routes.sort_by(|a, b| a.file_path.cmp(&b.file_path));
        let actual: Vec<_> = routes
            .iter()
            .map(|n| (n.file_path.as_str(), n.name.as_str(), n.language))
            .collect();
        assert_eq!(
            actual,
            [
                ("src/pages/api/posts.ts", "/api/posts", Language::Typescript),
                (
                    "src/pages/blog/[slug].astro",
                    "/blog/:slug",
                    Language::Astro
                ),
                ("src/pages/index.astro", "/", Language::Astro),
            ]
        );
        // Discovery/extraction did see _draft; only its route must be absent.
        assert!(index
            .store
            .nodes_by_file("src/pages/_draft.astro")
            .unwrap()
            .iter()
            .any(|n| n.kind == NodeKind::Component));

        for (file, route_name, component_name, route_id) in [
            (
                "src/pages/index.astro",
                "/",
                "index",
                "route:src/pages/index.astro:/:1",
            ),
            (
                "src/pages/blog/[slug].astro",
                "/blog/:slug",
                "[slug]",
                "route:src/pages/blog/[slug].astro:/blog/:slug:1",
            ),
        ] {
            let route = index.named(file, route_name);
            assert_eq!(route.id, route_id);
            let component = index.named(file, component_name);
            assert_eq!(component.kind, NodeKind::Component);
            assert_eq!(component.file_path, file);
            assert_framework_edge(&index, &route, &component, EdgeKind::Calls, "astro", 0.95);
        }
        let file = "src/pages/api/posts.ts";
        let endpoint = index.named(file, "/api/posts");
        assert_eq!(endpoint.id, "route:src/pages/api/posts.ts:/api/posts:1");
        let handler = index.named(file, "GET");
        assert_eq!(handler.kind, NodeKind::Function);
        let edges = index
            .store
            .edges_out(&endpoint.id, &[EdgeKind::References])
            .unwrap();
        assert_eq!(edges.len(), 1, "{edges:?}");
        assert_eq!(edges[0].target, handler.id);
    }),
];
