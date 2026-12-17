//! `search_nodes` over a real index and its sidecar, porting the fork's tests: `search-field-filters.test.ts`
//! whole (limits 1/2/10, offset paging, non-ASCII, `%`/`_`, OR/AND, empty), the #982 ranking
//! (`deprioritize-config.test.ts`), `name-lookup-index.test.ts` (ASCII-only fold), `fts5-fallback.test.ts` (no
//! sidecar), plus a sync seen through the sidecar and equal scores in row order. The nodes are written as the
//! fork's extractor would give them for each fixture's sources (a file node, then the file's symbols).

#[path = "search_raw_kind.rs"]
mod search_raw_kind;

use std::sync::Arc;

use ::shared_model::Node;
use ::shared_model::NodeKind as K;
use ::search_catalog::exact_name_supplement;
use ::search_catalog::Candidate;
use ::search_catalog::CandidateFilters;
use ::search_rank::SearchOptions;

use crate::search_index::{sym, SearchIndex};

/// A file node and one function node per name, ids `file:<path>` and `function:<path>#<name>`.
fn file_with(path: &str, functions: &[String]) -> Vec<Node> {
    let base = path.rsplit('/').next().unwrap_or(path);
    let mut nodes = vec![sym(&format!("file:{path}"), K::File, base, path, path)];
    nodes.extend(functions.iter().map(|name| {
        let mut n = sym(
            &format!("function:{path}#{name}"),
            K::Function,
            name,
            name,
            path,
        );
        n.signature = Some(format!("{name}(): void"));
        n
    }));
    nodes
}

fn strings(names: &[&str]) -> Vec<String> {
    names.iter().map(|s| s.to_string()).collect()
}

/// The fixture of `search-field-filters.test.ts`.
fn field_filter_nodes() -> Vec<Node> {
    let spellings = (0..64u32).map(|mask| {
        let tail: String = "etUser"
            .chars()
            .enumerate()
            .map(|(i, c)| {
                if mask & (1 << i) != 0 {
                    c.to_ascii_uppercase()
                } else {
                    c.to_ascii_lowercase()
                }
            })
            .collect();
        format!("G{tail}")
    });
    let noise: Vec<String> = (0..120)
        .map(|i| format!("authenticate{i}"))
        .chain(["authenticate".to_string()])
        .chain((0..120).map(|i| format!("aaaNeedle{i}")))
        .chain(spellings)
        .chain((0..6).map(|i| format!("Ärger{i}")))
        .collect();
    let mut nodes = file_with("aaa/noise.ts", &noise);
    nodes.extend(file_with(
        "product/handler.ts",
        &strings(&[
            "authenticateUserHandler",
            "zzNeedleHandler",
            "zzzRareHandler",
            "getUser",
        ]),
    ));
    nodes.extend(file_with("Ünicode/straße.ts", &strings(&["Öffnen"])));
    nodes.extend(file_with("Ünicode/kelvin.ts", &strings(&["\u{212A}elvin"])));
    nodes.extend(file_with(
        "percent%/under_score/literal.ts",
        &strings(&["percent_name"]),
    ));
    nodes.extend(file_with(
        "percentX/underXscore/decoy.ts",
        &strings(&["percentXname"]),
    ));
    nodes
}

mod filters;
use filters::*;

mod deprioritize;
use deprioritize::*;

mod names;
use names::*;

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_field_filters_find_what_they_ask_for_at_every_limit_from_every_source,
        rit_field_filters_page_with_an_offset_through_what_they_let_through,
        rit_field_filters_fold_non_ascii_case_and_take_percent_and_underscore_literally,
        rit_field_filters_or_within_a_family_and_and_across,
        rit_field_filters_nothing_passes_gives_nothing_and_no_filters_leave_the_search_alone,
        rit_deprioritized_paths_rank_below_product_code_but_stay_findable_982,
        rit_exact_names_fold_ascii_case_only,
        rit_without_a_sidecar_the_search_is_like_then_fuzzy,
        rit_a_synced_file_is_seen_and_its_old_hits_are_gone,
        rit_equal_scores_keep_row_order,
    );
    search_raw_kind::cases(cases);
}
