//! `has_synthesis_pattern`: whether a file can feed a ported synthesis pass (fork 4fdda779,
//! callback-synthesizer.ts:5309-5325).

use std::sync::OnceLock;

use regex::Regex;

use resolve_const_alias::has_const_alias_shape;
use resolve_jsx_candidates::has_markup;
use resolve_jsx_tags::wraps_component;
use resolve_test_request::has_test_request_pattern;

fn declaration_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\b(?:class|interface|protocol|trait|impl|extends|implements|expect|actual)\b")
            .expect("literal regex")
    })
}

/// True when the file can feed one of the ported registry rows (testRequestEdges, jsxEdges, svelteKitEdges,
/// pascalEdges, ifaceEdges, mybatisEdges, svelteKitPageEdges, svelteKitLinkEdges, constAliasEdges): an `.xml` path
/// (mybatis's mapper side, fork :5312), a `.svelte` path (the SvelteKit rows read pages, layouts and their markup,
/// fork :5312), a `.dfm` or `.fmx` path (pascalEdges links a unit to its form, fork :5312; the suffixes are
/// case-sensitive there), a `.go` path (any Go file can hold the declarations the interface passes read, fork
/// :5318-5320), a declaration word the interface passes read (fork :5317), a Java, Kotlin or PHP test file that names a
/// request client (`has_test_request_pattern`, fork :5321; a Pest test often holds no declaration word), markup (`</`,
/// `/>`, fork :5322), a call that wraps a component (`styled(Button)`, fork :5323-5324), or a JavaScript or TypeScript
/// declaration shaped like a const alias (`has_const_alias_shape`, constAliasEdges's gate, fork :5325). The fork's
/// clauses for unported rows are left out: the other extensions on :5312, the cross-tier and Tauri clauses of :5321,
/// and the `render|build|setState|…|href` words of :5322, which feed renderEdges and the other unported rows. The fork
/// keeps its gate in step with its passes (fork :5308), so each pass ported adds its own clause here.
pub fn has_synthesis_pattern(file_path: &str, content: &str) -> bool {
    file_path.ends_with(".xml")
        || file_path.ends_with(".svelte")
        || file_path.ends_with(".dfm")
        || file_path.ends_with(".fmx")
        || file_path.ends_with(".go")
        || declaration_re().is_match(content)
        || has_test_request_pattern(file_path, content)
        || has_markup(content)
        || wraps_component(content)
        || has_const_alias_shape(file_path, content)
}
