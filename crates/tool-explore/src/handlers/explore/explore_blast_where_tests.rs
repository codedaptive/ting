// codechi:test zut
use super::explore_blast_where;

#[test]
fn zut_explore_blast_where_splits_code_and_view_callers() {
    let cases: &[(&[&str], &str)] = &[
        (&["a.ts", "b.ts"], " in `a.ts`, `b.ts`"),
        (
            &["a.ts", "b.ts", "c.ts", "d.ts", "e.ts", "f.ts"],
            " in `a.ts`, `b.ts`, `c.ts`, `d.ts` +2 more",
        ),
        (&["src/App.vue"], " in 1 view: `src/App.vue`"),
        (
            &["a.svelte", "b.svelte", "c.astro"],
            " in 3 views: `a.svelte`, `b.svelte`, `c.astro`",
        ),
        (
            &["src/A.vue", "src/util.ts", "src/B.vue"],
            " in `src/util.ts`; 2 views: `src/A.vue`, `src/B.vue`",
        ),
        (
            &["v1.vue", "v2.vue", "v3.vue", "v4.vue", "v5.vue", "v6.vue"],
            " in 6 views: `v1.vue`, `v2.vue`, `v3.vue`, `v4.vue` +2",
        ),
        (&["src/App.Vue"], " in 1 view: `src/App.Vue`"),
        (
            &["src/__tests__/App.vue", "src/util.ts"],
            " in `src/util.ts`",
        ),
        (&["src/__tests__/App.vue", "src/__tests__/util.ts"], ""),
        (
            &[
                "src/A.svelte",
                "src/__tests__/A.svelte",
                "src/B.astro",
                "src/__tests__/B.astro",
                "src/C.svelte",
                "src/__tests__/C.svelte",
                "src/D.astro",
                "src/__tests__/D.astro",
            ],
            " in 4 views: `src/A.svelte`, `src/B.astro`, `src/C.svelte`, `src/D.astro`",
        ),
    ];
    let mut failures = Vec::new();
    for &(paths, expected) in cases {
        let files: Vec<String> = paths.iter().map(|path| (*path).to_string()).collect();
        let actual = explore_blast_where(&files);
        if actual != expected {
            failures.push(format!("{paths:?}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
