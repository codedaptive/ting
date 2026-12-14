//! SvelteKit navigation. Three integration tests index a small SvelteKit project into a real store with extract's
//! extraction for the detected frameworks (`support::synth_index::SynthIndex::with_frameworks`), resolve it with the
//! default registry, then synthesize by `synthesize_store`; one test runs detection in memory. They cover detection of
//! `@sveltejs/kit` (fork 4fdda779 frameworks/sveltekit-router.ts:130-132, package-deps.ts:122-125), `goto` and
//! `redirect` claimed and resolved to the route nodes svelte.ts:154-190 extracts, with a conditional's other arm as
//! an extra edge (sveltekit-router.ts:144-180, index.ts:2204-2215), and the three SvelteKit synthesis rows
//! (callback-synthesizer.ts:3705-3745, sveltekit-synthesizer.ts:47-163, registered :5370, :5438-5439).

use ::resolve_frameworks::FrameworkRegistry;
use ::resolve_context_memory::MemoryContext;
use ::shared_model::{Edge, EdgeKind, NodeKind, Provenance};

use crate::support::synth_index::{metadata_json, SynthIndex};

const KIT: &str = r#"{"devDependencies":{"@sveltejs/kit":"^2.0.0","svelte":"^5.0.0"}}"#;
const SVELTE_ONLY: &str = r#"{"devDependencies":{"svelte":"^5.0.0"}}"#;

const FILES: [(&str, &str); 6] = [
    (
        "src/routes/+page.svelte",
        "<script>\n\texport let data;\n</script>\n\n<a href=\"/login\">Sign in</a>\n",
    ),
    ("src/routes/+page.server.js", "export async function load() {\n\treturn {};\n}\n"),
    ("src/routes/login/+page.svelte", "<h1>Login</h1>\n<a href=\"/editor\">Editor</a>\n"),
    (
        "src/routes/login/+page.server.js",
        "import { redirect } from '@sveltejs/kit';\n\nexport async function load({ locals }) {\n\tif (locals.user) redirect(307, '/');\n}\n",
    ),
    ("src/routes/editor/+page.svelte", "<h1>Editor</h1>\n"),
    (
        "src/lib/nav.js",
        "import { goto } from '$app/navigation';\n\nexport function leave(ok) {\n\tgoto(ok ? '/login' : '/editor');\n}\n\nexport function home() {\n\tconst href = '/';\n\tgoto(href);\n}\n",
    ),
];

const HOME: &str = "route:src/routes/+page.svelte:/:1";
const LOGIN: &str = "route:src/routes/login/+page.svelte:/login:1";
const EDITOR: &str = "route:src/routes/editor/+page.svelte:/editor:1";

/// A route node by its id (the fork's `route:<file>:<path>:1`), any other node as `file:line`.
fn label(index: &SynthIndex, id: &str) -> String {
    if id.starts_with("route:") {
        id.to_string()
    } else {
        index.at(id)
    }
}

/// Every stored edge of `kind`, read out of every node.
fn edges_of(index: &SynthIndex, kind: EdgeKind) -> Vec<Edge> {
    let mut out = Vec::new();
    for node_kind in NodeKind::ALL {
        for n in index.store().nodes_by_kind(*node_kind).expect("read nodes") {
            out.extend(index.store().edges_out(&n.id, &[kind]).expect("read edges"));
        }
    }
    out
}

fn text(edge: &Edge, key: &str) -> String {
    edge.metadata
        .as_ref()
        .and_then(|m| m.get(key))
        .map_or_else(|| "-".to_string(), |v| v.as_str().map_or_else(|| v.to_string(), str::to_string))
}

/// Each resolver-made `navigates` edge: source, target, line, href, method, confidence, strategy, framework.
fn navigation_rows(index: &SynthIndex) -> Vec<String> {
    let mut rows: Vec<String> = edges_of(index, EdgeKind::Navigates)
        .iter()
        .map(|e| {
            format!(
                "{} -> {} @{:?} {} {} {} {} {}",
                label(index, &e.source),
                label(index, &e.target),
                e.line,
                text(e, "href"),
                text(e, "navMethod"),
                text(e, "confidence"),
                text(e, "resolvedBy"),
                text(e, "framework")
            )
        })
        .collect();
    rows.sort();
    rows
}

pub(crate) const CASES: &[crate::Case] = &[
    // sveltekit-router.ts:130-132 with package-deps.ts:122-125, registered after svelte (frameworks/index.ts:59-61).
    ("zit_the_default_registry_detects_sveltekit_only_where_the_kit_is_declared", || {
        let names = |manifest: &str| {
            let mut project = MemoryContext::default();
            for (path, content) in FILES {
                project.add_file(path, content);
            }
            project.add_file("package.json", manifest);
            FrameworkRegistry::default()
                .detect(&project)
                .iter()
                .map(|f| f.name().to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(names(KIT), ["svelte", "sveltekit-router"]);
        assert_eq!(names(SVELTE_ONLY), ["svelte"]);
    }),
    // sveltekit-router.ts:134-180: `redirect` reads its second argument, `goto` its first; a conditional's first arm is
    // the reference's edge and the other rides as an extra target without the framework stamp (index.ts:2204-2215); a
    // bare local is read through its `const` (expo-router.ts:481-513).
    ("rit_goto_and_redirect_resolve_to_the_extracted_route_nodes", || {
        let index = SynthIndex::with_frameworks(&FILES, &[("package.json", KIT)]);
        let answer = "0.95 framework";
        assert_eq!(
            navigation_rows(&index),
            [
                format!("src/lib/nav.js:3 -> {EDITOR} @Some(4) /editor goto {answer} -"),
                format!("src/lib/nav.js:3 -> {LOGIN} @Some(4) /login goto {answer} sveltekit-router"),
                format!("src/lib/nav.js:7 -> {HOME} @Some(9) / goto {answer} sveltekit-router"),
                format!("src/routes/login/+page.server.js:3 -> {HOME} @Some(4) / redirect {answer} sveltekit-router"),
            ]
        );
    }),
    // sveltekit-router.ts:130-132: without `@sveltejs/kit` the router is not detected and no call navigates.
    ("rit_without_the_kit_no_call_navigates", || {
        let index = SynthIndex::with_frameworks(&FILES, &[("package.json", SVELTE_ONLY)]);
        assert_eq!(navigation_rows(&index), Vec::<String>::new());
    }),
    // callback-synthesizer.ts:3705-3745 (sveltekit-load), sveltekit-synthesizer.ts:142-163 (sveltekit-page) and :47-118
    // (sveltekit-link), through `synthesize_store` and the store.
    ("rit_the_three_sveltekit_passes_run_through_synthesis", || {
        let index = SynthIndex::with_frameworks(&FILES, &[("package.json", KIT)]);
        assert_eq!(index.synthesize(), 7);
        let mut rows: Vec<String> = index
            .synthesized()
            .iter()
            .map(|e| {
                assert_eq!(e.provenance, Some(Provenance::Heuristic), "{e:?}");
                format!(
                    "{} {} -> {} @{:?} {}",
                    e.kind.as_str(),
                    label(&index, &e.source),
                    label(&index, &e.target),
                    e.line,
                    metadata_json(e)
                )
            })
            .collect();
        rows.sort();
        let load = |page: &str, loader: &str, line: u32| {
            format!(
                "calls {page}:1 -> {loader}:{line} @Some(1) {{\"synthesizedBy\":\"sveltekit-load\",\"via\":\"load\",\"registeredAt\":\"{loader}:{line}\"}}"
            )
        };
        let page = |route: &str, file: &str| {
            format!(
                "calls {route} -> {file}:1 @Some(1) {{\"synthesizedBy\":\"sveltekit-page\",\"registeredAt\":\"{file}\"}}"
            )
        };
        let link = |file: &str, route: &str, line: u32, href: &str| {
            format!(
                "navigates {file}:1 -> {route} @Some({line}) {{\"synthesizedBy\":\"sveltekit-link\",\"href\":\"{href}\",\"navMethod\":\"a\",\"registeredAt\":\"{file}:{line}\"}}"
            )
        };
        let mut expected = vec![
            load("src/routes/+page.svelte", "src/routes/+page.server.js", 1),
            load("src/routes/login/+page.svelte", "src/routes/login/+page.server.js", 3),
            page(HOME, "src/routes/+page.svelte"),
            page(LOGIN, "src/routes/login/+page.svelte"),
            page(EDITOR, "src/routes/editor/+page.svelte"),
            link("src/routes/+page.svelte", LOGIN, 5, "/login"),
            link("src/routes/login/+page.svelte", EDITOR, 2, "/editor"),
        ];
        expected.sort();
        assert_eq!(rows, expected);
    }),
];
